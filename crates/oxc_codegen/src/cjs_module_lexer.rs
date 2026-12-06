//! Workarounds for [cjs-module-lexer].
//!
//! `cjs-module-lexer` is the heuristic parser Node uses (under
//! `--experimental-require-module` and on `require()` of an ESM graph) to
//! discover the named exports of a CommonJS module without executing it. It
//! does **not** run a real JS parser — it pattern-matches a fixed set of
//! syntactic shapes that bundlers (Babel, TypeScript, Rollup) emit when
//! lowering ESM to CJS. If codegen rewrites any of those shapes in a way
//! the heuristic doesn't recognise, Node silently drops the affected exports
//! and downstream `import { x } from "cjs-pkg"` fails at runtime.
//!
//! Two codegen options can break `cjs-module-lexer`:
//!
//! 1. **`minify`** (see <https://github.com/oxc-project/oxc/issues/22342>):
//!    `print_string_literal`'s `allow_backtick: true` tie-breaker in
//!    `calculate_quote_maybe_backtick` prefers backtick on equal cost, turning
//!    `"default"` into `` `default` ``. The lexer's pattern matcher accepts only
//!    plain string literals at the positions below, so we hand-print those
//!    positions with `allow_backtick: false`.
//! 2. **`ascii_only`** (see <https://github.com/oxc-project/oxc/issues/26514>):
//!    `cjs-module-lexer` does not support `\u` escapes in identifiers. Escaping
//!    non-ASCII identifiers hides `exports.café = …`, `module.exports.café = …`,
//!    `module.exports = { … }` (both non-ASCII keys and exports/re-exports
//!    affected by escaped value/spread identifiers), and `Object.defineProperty`
//!    getter member accesses `return _dep.café`. Under `ascii_only`, we print
//!    affected property names as plain quoted string literals and, when an
//!    escaped value/spread/method inside `module.exports = { … }` would hide
//!    named exports or `...require(...)` re-exports, emit an unreachable
//!    `0 && (module.exports = { … })` hint (matching the shape esbuild emits
//!    and `oxc_minifier` preserves).
//!
//!    Known inherent `cjs-module-lexer` limitation: in `Object.defineProperty`
//!    getters whose returned base identifier itself contains `\u` (such as
//!    `get() { return café; }` or `get() { return 依赖.foo; }`),
//!    `cjs-module-lexer` records an `unsafeGetter` veto that overrides even
//!    `0 &&` hints and cannot be rewritten without altering binding semantics.
//!
//! The positions we preserve:
//!
//! | Helper                                    | Pattern                                                                |
//! | ----------------------------------------- | ---------------------------------------------------------------------- |
//! | [`try_print_require_call`]                | `require("...")`                                                       |
//! | [`try_print_define_property_call`]        | `Object.defineProperty(_, "name", ...)` / `Reflect....`                |
//! | [`try_print_exports_assignment_target`]   | `exports[STR] = ...` / `exports.<non-ascii> = ...` / `module.exports…` |
//! | [`try_print_exports_object_assignment`]   | `module.exports = { ... }` under `ascii_only`                          |
//! | [`try_print_equality_string`]             | `key === "default"` / `key === "__esModule"` (and `==` / `!=` / `!==`) |
//!
//! Each helper returns `true` if it printed the construct, so the caller can
//! fall back to the default print path when the helper declines.
//!
//! [cjs-module-lexer]: https://github.com/nodejs/cjs-module-lexer

use oxc_ast::ast::{
    Argument, AssignmentExpression, AssignmentOperator, AssignmentTarget, BindingPattern,
    CallExpression, ChainElement, Expression, Function, ObjectExpression, ObjectMethodKind,
    ObjectMethodProperty, ObjectProperty, ObjectPropertyKind, PropertyKey, ReturnStatement,
    SimpleAssignmentTarget, Statement, StaticMemberExpression,
};
use oxc_span::GetSpan;
use oxc_str::JSStr;
use oxc_syntax::{
    operator::{BinaryOperator, LogicalOperator, UnaryOperator},
    precedence::{GetPrecedence, Precedence},
};

use crate::{
    Codegen, Context,
    binary_expr_visitor::{BinaryishOperator, lower_precedence},
    r#gen::{Gen, GenExpr},
};

/// Return `true` if `expr` prints as `exports` (respecting symbol renames).
fn is_exports_identifier(p: &Codegen<'_>, expr: &Expression<'_>) -> bool {
    matches!(expr, Expression::Identifier(id) if p.get_identifier_reference_name(id) == "exports")
}

/// Return `true` if `expr` prints as `module.exports` (respecting symbol renames).
fn is_module_exports_member(p: &Codegen<'_>, expr: &Expression<'_>) -> bool {
    matches!(
        expr,
        Expression::StaticMemberExpression(member)
            if !member.optional
                && member.property.name == "exports"
                && matches!(
                    &member.object,
                    Expression::Identifier(id) if p.get_identifier_reference_name(id) == "module"
                )
    )
}

/// Return `true` if `target` prints as `module.exports` (respecting symbol renames).
fn is_module_exports_target(p: &Codegen<'_>, target: &AssignmentTarget<'_>) -> bool {
    matches!(
        target,
        AssignmentTarget::StaticMemberExpression(member)
            if !member.optional
                && member.property.name == "exports"
                && matches!(
                    &member.object,
                    Expression::Identifier(id) if p.get_identifier_reference_name(id) == "module"
                )
    )
}

/// Return `true` if `expr` prints as `exports` or `module.exports`.
fn is_exports_or_module_exports(p: &Codegen<'_>, expr: &Expression<'_>) -> bool {
    is_exports_identifier(p, expr) || is_module_exports_member(p, expr)
}

/// Print `require("...")` with a plain string literal so `cjs-module-lexer`
/// can detect re-export sources.
///
/// Skips the argument comments that `print_arguments` would preserve.
pub fn try_print_require_call(p: &mut Codegen<'_>, call: &CallExpression<'_>) -> bool {
    if !p.options.minify {
        return false;
    }
    let Some(str_lit) = call.common_js_require() else {
        return false;
    };
    p.print_ascii_byte(b'(');
    p.print_string_literal(str_lit, false);
    p.add_source_mapping_end(call.span);
    p.print_ascii_byte(b')');
    true
}

/// Print `Object.defineProperty(_, "name", ...)` / `Reflect.defineProperty(...)`
/// with the property-name argument as a plain string literal so
/// `cjs-module-lexer` can detect the export.
///
/// Under `ascii_only`, also rewrites a getter body of the form
/// `return obj.nonAsciiProp` (or `return obj["nonAscii"]` under `minify`) to
/// a plain-string computed member access so `cjs-module-lexer` does not reject
/// the export as an unsafe getter.
///
/// Skips argument comments when `minify` is enabled; preserves them otherwise.
pub fn try_print_define_property_call(
    p: &mut Codegen<'_>,
    call: &CallExpression<'_>,
    ctx: Context,
) -> bool {
    if !p.options.minify && !p.options.ascii_only {
        return false;
    }
    let Some(Argument::StringLiteral(name)) = call.arguments.get(1) else {
        return false;
    };
    if !call.callee.is_specific_member_access("Object", "defineProperty")
        && !call.callee.is_specific_member_access("Reflect", "defineProperty")
    {
        return false;
    }
    let rewrite_getter_desc = p.options.ascii_only
        && call
            .arguments
            .first()
            .and_then(Argument::as_expression)
            .is_some_and(|arg| is_exports_or_module_exports(p, arg))
        && call
            .arguments
            .get(2)
            .and_then(|arg| match arg {
                Argument::ObjectExpression(obj) => Some(obj.as_ref()),
                _ => None,
            })
            .is_some_and(|desc| has_ascii_only_getter_member(p, desc));
    if !p.options.minify && !rewrite_getter_desc {
        return false;
    }
    p.print_ascii_byte(b'(');
    let has_comment_before_right_paren =
        !p.options.minify && call.span.end > 0 && p.has_comment(call.span.end - 1);
    let has_comment = !p.options.minify
        && (has_comment_before_right_paren
            || call.arguments.iter().any(|item| p.has_comment(item.span().start)));

    let print_arg = |p: &mut Codegen<'_>, i: usize, arg: &Argument<'_>| {
        if i == 1 {
            p.print_string_literal(name, false);
        } else if i == 2
            && rewrite_getter_desc
            && let Argument::ObjectExpression(desc) = arg
        {
            print_define_property_descriptor(p, desc, ctx);
        } else {
            arg.print(p, ctx);
        }
    };

    if has_comment {
        p.indent();
        for (i, arg) in call.arguments.iter().enumerate() {
            if i != 0 {
                p.print_comma();
            }
            if p.print_expr_comments(arg.span().start) {
                p.print_indent();
            } else {
                p.print_soft_newline();
                p.print_indent();
            }
            print_arg(p, i, arg);
        }
        // Handle `/* comment */);`
        if !has_comment_before_right_paren
            || (call.span.end > 0 && !p.print_expr_comments(call.span.end - 1))
        {
            p.print_soft_newline();
        }
        p.dedent();
        p.print_indent();
    } else {
        for (i, arg) in call.arguments.iter().enumerate() {
            if i != 0 {
                p.print_comma();
                p.print_soft_space();
            }
            print_arg(p, i, arg);
        }
    }
    p.add_source_mapping_end(call.span);
    p.print_ascii_byte(b')');
    true
}

/// Extract a getter's `return obj.nonAsciiProp` (or `return obj["..."]` under `minify`)
/// member access when it matches the shape `cjs-module-lexer` accepts.
fn find_define_property_getter_return<'a>(
    p: &Codegen<'_>,
    func: &'a Function<'a>,
) -> Option<&'a ReturnStatement<'a>> {
    if func.r#async
        || func.generator
        || !func.params.is_empty()
        || func.params.rest.is_some()
        || func.this_param.is_some()
    {
        return None;
    }
    let body = func.body.as_ref()?;
    if !body.directives.is_empty() || body.statements.len() != 1 {
        return None;
    }
    let Statement::ReturnStatement(ret) = &body.statements[0] else {
        return None;
    };
    match ret.argument.as_ref()? {
        Expression::StaticMemberExpression(member)
            if !member.optional
                && !member.property.name.is_ascii()
                && matches!(
                    &member.object,
                    Expression::Identifier(id) if p.get_identifier_reference_name(id).is_ascii()
                ) =>
        {
            Some(ret)
        }
        Expression::ComputedMemberExpression(member)
            if p.options.minify
                && !member.optional
                && matches!(
                    &member.object,
                    Expression::Identifier(id) if p.get_identifier_reference_name(id).is_ascii()
                )
                && matches!(&member.expression, Expression::StringLiteral(_)) =>
        {
            Some(ret)
        }
        _ => None,
    }
}

fn has_ascii_only_getter_member(p: &Codegen<'_>, desc: &ObjectExpression<'_>) -> bool {
    desc.properties.iter().any(|item| match item {
        ObjectPropertyKind::ObjectProperty(prop) => {
            matches!(&prop.key, PropertyKey::StaticIdentifier(id) if id.name == "get")
                && matches!(
                    &prop.value,
                    Expression::FunctionExpression(func)
                        if find_define_property_getter_return(p, func).is_some()
                )
        }
        ObjectPropertyKind::MethodProperty(method) => {
            method.kind == ObjectMethodKind::Method
                && matches!(&method.key, PropertyKey::StaticIdentifier(id) if id.name == "get")
                && find_define_property_getter_return(p, &method.value).is_some()
        }
        ObjectPropertyKind::SpreadProperty(_) => false,
    })
}

fn print_define_property_getter_body(
    p: &mut Codegen<'_>,
    func: &Function<'_>,
    ret: &ReturnStatement<'_>,
    ctx: Context,
) {
    let Some(body) = &func.body else {
        return;
    };
    let span_end = body.span.end;
    let comments_at_end = if span_end > 0 { p.get_comments(span_end - 1) } else { None };
    p.print_curly_braces(body.span, false, |p| {
        p.print_comments_at(ret.span.start);
        p.print_indent();
        p.print_space_before_identifier();
        p.add_source_mapping(ret.span);
        p.print_str("return");
        p.print_soft_space();
        match ret.argument.as_ref() {
            Some(Expression::StaticMemberExpression(member)) => {
                print_static_member_as_computed_string(p, member, ctx);
            }
            Some(Expression::ComputedMemberExpression(member)) => {
                member.object.print_expr(
                    p,
                    Precedence::Postfix,
                    ctx.intersection(Context::FORBID_CALL),
                );
                p.print_ascii_byte(b'[');
                if let Expression::StringLiteral(key) = &member.expression {
                    p.print_string_literal(key, false);
                }
                p.print_ascii_byte(b']');
            }
            _ => unreachable!(),
        }
        p.print_semicolon_after_statement();
        if let Some(comments) = comments_at_end {
            p.print_comments(&comments);
            p.clear_pending_indent_space();
        }
    });
    p.needs_semicolon = false;
}

fn print_define_property_getter_function(
    p: &mut Codegen<'_>,
    func: &Function<'_>,
    ret: &ReturnStatement<'_>,
    ctx: Context,
) {
    let ctx = ctx.and_forbid_call(false);
    p.wrap(func.pife, |p| {
        if func.pife {
            p.print_leading_comments_anchored_to_self(func.span.start);
        }
        p.print_space_before_identifier();
        p.add_source_mapping(func.span);
        p.print_str("function");
        if let Some(id) = &func.id {
            p.print_space_before_identifier();
            id.print(p, ctx);
        }
        if let Some(type_parameters) = &func.type_parameters {
            type_parameters.print(p, ctx);
        }
        p.print_str("()");
        if let Some(return_type) = &func.return_type {
            p.print_colon();
            p.print_soft_space();
            return_type.print(p, ctx);
        }
        p.print_soft_space();
        print_define_property_getter_body(p, func, ret, ctx);
    });
}

fn print_object_with<F>(p: &mut Codegen<'_>, obj: &ObjectExpression<'_>, mut print_prop: F)
where
    F: FnMut(&mut Codegen<'_>, usize, &ObjectPropertyKind<'_>),
{
    let len = obj.properties.len();
    let is_multi_line = len > 1;
    let has_comment = p.has_comment(obj.span.start);
    p.wrap(has_comment, |p| {
        if has_comment {
            p.print_leading_comments(obj.span.start);
            p.print_indent();
        }
        p.add_source_mapping(obj.span);
        p.print_ascii_byte(b'{');
        if is_multi_line {
            p.indent();
        }
        for (i, item) in obj.properties.iter().enumerate() {
            if i != 0 {
                p.print_comma();
            }
            if is_multi_line {
                p.print_soft_newline();
                p.print_comments_at(item.span().start);
                p.print_indent();
            } else {
                p.print_soft_space();
                if let Some(comments) = p.get_comments(item.span().start) {
                    p.print_comments(&comments);
                    p.consume_pending_indent_space();
                }
            }
            print_prop(p, i, item);
        }
        if is_multi_line {
            p.print_soft_newline();
            p.dedent();
            p.print_indent();
        } else if len > 0 {
            p.print_soft_space();
        }
        p.add_source_mapping_end(obj.span);
        p.print_ascii_byte(b'}');
    });
}

fn print_define_property_descriptor(
    p: &mut Codegen<'_>,
    desc: &ObjectExpression<'_>,
    ctx: Context,
) {
    print_object_with(p, desc, |p, _, item| match item {
        ObjectPropertyKind::ObjectProperty(prop) if matches!(&prop.key, PropertyKey::StaticIdentifier(id) if id.name == "get") => {
            if let Expression::FunctionExpression(func) = &prop.value
                && let Some(ret) = find_define_property_getter_return(p, func)
            {
                p.add_source_mapping(prop.span);
                prop.key.print(p, ctx);
                p.print_colon();
                p.print_soft_space();
                p.print_leading_comments_before_expression(&prop.value);
                print_define_property_getter_function(p, func, ret, ctx);
            } else {
                item.print(p, ctx);
            }
        }
        ObjectPropertyKind::MethodProperty(method)
            if method.kind == ObjectMethodKind::Method
                && matches!(&method.key, PropertyKey::StaticIdentifier(id) if id.name == "get") =>
        {
            if let Some(ret) = find_define_property_getter_return(p, &method.value) {
                p.add_source_mapping(method.span);
                method.key.print(p, ctx);
                if let Some(type_parameters) = &method.value.type_parameters {
                    type_parameters.print(p, ctx);
                }
                p.print_str("()");
                if let Some(return_type) = &method.value.return_type {
                    p.print_colon();
                    p.print_soft_space();
                    return_type.print(p, ctx);
                }
                p.print_soft_space();
                print_define_property_getter_body(p, &method.value, ret, ctx);
            } else {
                item.print(p, ctx);
            }
        }
        _ => item.print(p, ctx),
    });
}

fn print_static_member_as_computed_string(
    p: &mut Codegen<'_>,
    member: &StaticMemberExpression<'_>,
    ctx: Context,
) {
    member.object.print_expr(p, Precedence::Postfix, ctx.intersection(Context::FORBID_CALL));
    p.print_ascii_byte(b'[');
    p.add_source_mapping_for_name(member.property.span, &member.property.name);
    p.print_string_impl(JSStr::from(member.property.name.as_str()), false);
    p.print_ascii_byte(b']');
}

/// Print `exports[STR] = …` / `module.exports[STR] = …` (under `minify`) and
/// `exports.<non-ascii> = …` / `module.exports.<non-ascii> = …` (under
/// `ascii_only`) with a plain string literal computed key so
/// `cjs-module-lexer` can detect the export.
pub fn try_print_exports_assignment_target(
    p: &mut Codegen<'_>,
    assign: &AssignmentExpression<'_>,
    ctx: Context,
) -> bool {
    if !p.options.minify && !p.options.ascii_only {
        return false;
    }
    match &assign.left {
        AssignmentTarget::ComputedMemberExpression(member) if p.options.minify => {
            let Expression::StringLiteral(key) = &member.expression else {
                return false;
            };
            if !member.object.is_specific_id("exports")
                && !member.object.is_specific_member_access("module", "exports")
            {
                return false;
            }
            member.object.print_expr(
                p,
                Precedence::Postfix,
                ctx.intersection(Context::FORBID_CALL),
            );
            if member.optional {
                p.print_str("?.");
            }
            p.print_ascii_byte(b'[');
            p.print_string_literal(key, false);
            p.print_ascii_byte(b']');
            true
        }
        AssignmentTarget::StaticMemberExpression(member)
            if p.options.ascii_only
                && assign.operator == AssignmentOperator::Assign
                && !member.optional
                && !member.property.name.is_ascii()
                && is_exports_or_module_exports(p, &member.object) =>
        {
            print_static_member_as_computed_string(p, member, ctx);
            true
        }
        _ => false,
    }
}

#[derive(Clone, Copy)]
enum HintKey<'a> {
    Identifier(&'a str),
    String(JSStr<'a>),
}

impl<'a> HintKey<'a> {
    fn as_js_str(self) -> JSStr<'a> {
        match self {
            Self::Identifier(name) => JSStr::from(name),
            Self::String(s) => s,
        }
    }

    fn print(self, p: &mut Codegen<'_>) {
        match self {
            Self::Identifier(name) if name.is_ascii() => p.print_str(name),
            Self::Identifier(name) => p.print_string_impl(JSStr::from(name), false),
            Self::String(s) => p.print_string_impl(s, false),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LeadingIdent {
    /// First emitted token is an ASCII identifier or keyword (e.g. `foo`, `function`, `class`, `new`, `typeof`).
    Ascii,
    /// First emitted token is a non-ASCII identifier (printed with `\u` under `ascii_only`).
    Escaped,
    /// First emitted token is not an identifier (e.g. `(`, `[`, `{`, `!`, `+`, `1`, `"..."`).
    None,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LiteralExportValueKind {
    /// Standalone ASCII identifier-shaped token (`foo`, `true`, `false`, `null`, `this`, `NaN`).
    /// `cjs-module-lexer` exports the key and continues scanning subsequent properties.
    Ascii,
    /// Standalone non-ASCII identifier (`café`, `é`).
    /// Escaping breaks `tryParseLiteralExports`, losing this export on C/WASM
    /// `cjs-module-lexer` and all subsequent exports/re-exports on every version.
    Escaped,
    /// Compound expression whose first emitted token is an ASCII identifier or keyword
    /// (e.g. `function() {}`, `class {}`, `async () => 1`, `_dep.x`, `fn()`, `new Foo()`, `typeof x`).
    /// `cjs-module-lexer` exports this key and then stops scanning the object literal.
    TerminalAscii,
    /// Compound expression whose first emitted token is a non-ASCII identifier
    /// (e.g. `é.x`, `café()`, `依赖 + 1`).
    /// Escaping loses this export before `tryParseLiteralExports` stops.
    TerminalEscaped,
    /// Expression whose first emitted token is not an identifier (e.g. `1`, `"s"`, `(a)`, `!x`).
    /// `cjs-module-lexer` stops immediately without exporting this key.
    Other,
}

fn leading_simple_assignment_target_ident(
    p: &Codegen<'_>,
    target: &SimpleAssignmentTarget<'_>,
    precedence: Precedence,
    ctx: Context,
) -> LeadingIdent {
    match target {
        SimpleAssignmentTarget::AssignmentTargetIdentifier(id) => {
            if p.get_identifier_reference_name(id).is_ascii() {
                LeadingIdent::Ascii
            } else {
                LeadingIdent::Escaped
            }
        }
        SimpleAssignmentTarget::StaticMemberExpression(m) => leading_identifier_kind(
            p,
            &m.object,
            Precedence::Postfix,
            ctx.intersection(Context::FORBID_CALL),
        ),
        SimpleAssignmentTarget::ComputedMemberExpression(m) => {
            if m.object
                .get_identifier_reference()
                .is_some_and(|r| p.get_identifier_reference_name(r) == "let")
            {
                return LeadingIdent::None;
            }
            leading_identifier_kind(
                p,
                &m.object,
                Precedence::Postfix,
                ctx.intersection(Context::FORBID_CALL),
            )
        }
        SimpleAssignmentTarget::PrivateFieldExpression(m) => leading_identifier_kind(
            p,
            &m.object,
            Precedence::Postfix,
            ctx.intersection(Context::FORBID_CALL),
        ),
        SimpleAssignmentTarget::TSAsExpression(e) => {
            if precedence >= Precedence::Compare {
                LeadingIdent::None
            } else {
                leading_identifier_kind(p, &e.expression, Precedence::Exponentiation, ctx)
            }
        }
        SimpleAssignmentTarget::TSSatisfiesExpression(e) => {
            if precedence >= Precedence::Compare {
                LeadingIdent::None
            } else {
                leading_identifier_kind(p, &e.expression, Precedence::Exponentiation, ctx)
            }
        }
        SimpleAssignmentTarget::TSNonNullExpression(e) => {
            leading_identifier_kind(p, &e.expression, Precedence::Postfix, ctx)
        }
        SimpleAssignmentTarget::TSTypeAssertion(_) => LeadingIdent::None,
    }
}

fn leading_identifier_kind(
    p: &Codegen<'_>,
    expr: &Expression<'_>,
    precedence: Precedence,
    ctx: Context,
) -> LeadingIdent {
    match expr.without_parentheses() {
        Expression::Identifier(id) => {
            if p.get_identifier_reference_name(id).is_ascii() {
                LeadingIdent::Ascii
            } else {
                LeadingIdent::Escaped
            }
        }
        Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_)
        | Expression::ThisExpression(_)
        | Expression::Super(_)
        | Expression::ImportMeta(_)
        | Expression::NewTarget(_) => LeadingIdent::Ascii,
        Expression::NumericLiteral(n) => {
            if n.value.is_nan() && !ctx.contains(Context::TYPESCRIPT) {
                LeadingIdent::Ascii
            } else {
                LeadingIdent::None
            }
        }
        Expression::FunctionExpression(f) => {
            if f.pife {
                LeadingIdent::None
            } else {
                LeadingIdent::Ascii
            }
        }
        Expression::ClassExpression(c) => {
            if c.decorators.is_empty() {
                LeadingIdent::Ascii
            } else {
                LeadingIdent::None
            }
        }
        Expression::ArrowFunctionExpression(f) => {
            if precedence >= Precedence::Assign || f.pife || ctx.forbid_in() {
                return LeadingIdent::None;
            }
            if f.r#async {
                return LeadingIdent::Ascii;
            }
            if p.options.minify
                && f.params.items.len() == 1
                && f.params.rest.is_none()
                && f.type_parameters.is_none()
                && f.return_type.is_none()
            {
                let param = &f.params.items[0];
                if param.decorators.is_empty()
                    && !param.has_modifier()
                    && param.type_annotation.is_none()
                    && param.initializer.is_none()
                    && !param.optional
                    && let BindingPattern::BindingIdentifier(id) = &param.pattern
                {
                    return if p.get_binding_identifier_name(id).is_ascii() {
                        LeadingIdent::Ascii
                    } else {
                        LeadingIdent::Escaped
                    };
                }
            }
            LeadingIdent::None
        }
        Expression::NewExpression(e) => {
            let pure = e.pure && p.options.print_annotation_comment();
            if precedence >= e.precedence() || (pure && precedence >= Precedence::Postfix) {
                LeadingIdent::None
            } else {
                LeadingIdent::Ascii
            }
        }
        Expression::UnaryExpression(e) => {
            if precedence >= e.precedence() {
                return LeadingIdent::None;
            }
            if matches!(
                e.operator,
                UnaryOperator::Typeof | UnaryOperator::Void | UnaryOperator::Delete
            ) {
                LeadingIdent::Ascii
            } else {
                LeadingIdent::None
            }
        }
        Expression::AwaitExpression(_) => {
            if precedence >= Precedence::Prefix {
                LeadingIdent::None
            } else {
                LeadingIdent::Ascii
            }
        }
        Expression::YieldExpression(_) => {
            if precedence >= Precedence::Assign {
                LeadingIdent::None
            } else {
                LeadingIdent::Ascii
            }
        }
        Expression::ImportExpression(_) => {
            if precedence >= Precedence::New || ctx.forbid_call() {
                LeadingIdent::None
            } else {
                LeadingIdent::Ascii
            }
        }
        Expression::StaticMemberExpression(m) => leading_identifier_kind(
            p,
            &m.object,
            Precedence::Postfix,
            ctx.intersection(Context::FORBID_CALL),
        ),
        Expression::ComputedMemberExpression(m) => {
            if m.object
                .get_identifier_reference()
                .is_some_and(|r| p.get_identifier_reference_name(r) == "let")
            {
                return LeadingIdent::None;
            }
            leading_identifier_kind(
                p,
                &m.object,
                Precedence::Postfix,
                ctx.intersection(Context::FORBID_CALL),
            )
        }
        Expression::PrivateFieldExpression(m) => leading_identifier_kind(
            p,
            &m.object,
            Precedence::Postfix,
            ctx.intersection(Context::FORBID_CALL),
        ),
        Expression::CallExpression(call) => {
            let pure = call.pure && p.options.print_annotation_comment();
            if precedence >= Precedence::New
                || ctx.forbid_call()
                || (pure && precedence >= Precedence::Postfix)
            {
                return LeadingIdent::None;
            }
            leading_identifier_kind(p, &call.callee, Precedence::Postfix, Context::empty())
        }
        Expression::ChainExpression(chain) => {
            if precedence >= Precedence::Postfix || ctx.forbid_call() {
                return LeadingIdent::None;
            }
            match &chain.expression {
                ChainElement::CallExpression(call) => {
                    let pure = call.pure && p.options.print_annotation_comment();
                    if precedence >= Precedence::New
                        || ctx.forbid_call()
                        || (pure && precedence >= Precedence::Postfix)
                    {
                        LeadingIdent::None
                    } else {
                        leading_identifier_kind(
                            p,
                            &call.callee,
                            Precedence::Postfix,
                            Context::empty(),
                        )
                    }
                }
                ChainElement::StaticMemberExpression(m) => leading_identifier_kind(
                    p,
                    &m.object,
                    Precedence::Postfix,
                    ctx.intersection(Context::FORBID_CALL),
                ),
                ChainElement::ComputedMemberExpression(m) => {
                    if m.object
                        .get_identifier_reference()
                        .is_some_and(|r| p.get_identifier_reference_name(r) == "let")
                    {
                        LeadingIdent::None
                    } else {
                        leading_identifier_kind(
                            p,
                            &m.object,
                            Precedence::Postfix,
                            ctx.intersection(Context::FORBID_CALL),
                        )
                    }
                }
                ChainElement::PrivateFieldExpression(m) => leading_identifier_kind(
                    p,
                    &m.object,
                    Precedence::Postfix,
                    ctx.intersection(Context::FORBID_CALL),
                ),
                ChainElement::TSNonNullExpression(e) => {
                    leading_identifier_kind(p, &e.expression, Precedence::Postfix, ctx)
                }
            }
        }
        Expression::TaggedTemplateExpression(t) => leading_identifier_kind(
            p,
            &t.tag,
            Precedence::Postfix,
            ctx.intersection(Context::FORBID_CALL),
        ),
        Expression::UpdateExpression(u) => {
            if u.prefix || precedence >= u.precedence() {
                LeadingIdent::None
            } else {
                leading_simple_assignment_target_ident(p, &u.argument, Precedence::Postfix, ctx)
            }
        }
        Expression::BinaryExpression(b) => {
            let op_prec = b.operator.precedence();
            if precedence >= op_prec || (b.operator == BinaryOperator::In && ctx.forbid_in()) {
                return LeadingIdent::None;
            }
            let left_prec = if b.operator == BinaryOperator::Exponential {
                if matches!(
                    &b.left,
                    Expression::UnaryExpression(_)
                        | Expression::AwaitExpression(_)
                        | Expression::TSTypeAssertion(_)
                        | Expression::NumericLiteral(_)
                        | Expression::BigIntLiteral(_)
                ) {
                    return LeadingIdent::None;
                }
                op_prec
            } else {
                lower_precedence(op_prec)
            };
            leading_identifier_kind(p, &b.left, left_prec, ctx)
        }
        Expression::LogicalExpression(l) => {
            let op_prec = l.operator.precedence();
            if precedence >= op_prec {
                return LeadingIdent::None;
            }
            if l.operator == LogicalOperator::Coalesce
                && matches!(
                    &l.left,
                    Expression::LogicalExpression(inner)
                        if matches!(inner.operator, LogicalOperator::And | LogicalOperator::Or)
                )
            {
                return LeadingIdent::None;
            }
            leading_identifier_kind(p, &l.left, lower_precedence(op_prec), ctx)
        }
        Expression::ConditionalExpression(c) => {
            if precedence >= Precedence::Conditional {
                LeadingIdent::None
            } else {
                leading_identifier_kind(
                    p,
                    &c.test,
                    Precedence::Conditional,
                    ctx & Context::FORBID_IN,
                )
            }
        }
        Expression::AssignmentExpression(a) => {
            if precedence >= Precedence::Assign {
                return LeadingIdent::None;
            }
            match &a.left {
                AssignmentTarget::AssignmentTargetIdentifier(id) => {
                    if p.get_identifier_reference_name(id).is_ascii() {
                        LeadingIdent::Ascii
                    } else {
                        LeadingIdent::Escaped
                    }
                }
                AssignmentTarget::StaticMemberExpression(m) => {
                    leading_identifier_kind(p, &m.object, Precedence::Postfix, Context::empty())
                }
                AssignmentTarget::ComputedMemberExpression(m) => {
                    if m.object
                        .get_identifier_reference()
                        .is_some_and(|r| p.get_identifier_reference_name(r) == "let")
                    {
                        LeadingIdent::None
                    } else {
                        leading_identifier_kind(p, &m.object, Precedence::Postfix, Context::empty())
                    }
                }
                AssignmentTarget::PrivateFieldExpression(m) => {
                    leading_identifier_kind(p, &m.object, Precedence::Postfix, Context::empty())
                }
                AssignmentTarget::TSAsExpression(e) => {
                    leading_identifier_kind(p, &e.expression, Precedence::Compare, Context::empty())
                }
                AssignmentTarget::TSSatisfiesExpression(e) => {
                    leading_identifier_kind(p, &e.expression, Precedence::Compare, Context::empty())
                }
                AssignmentTarget::TSNonNullExpression(e) => {
                    leading_identifier_kind(p, &e.expression, Precedence::Postfix, Context::empty())
                }
                _ => LeadingIdent::None,
            }
        }
        Expression::TSAsExpression(e) => {
            if precedence >= Precedence::Compare {
                LeadingIdent::None
            } else {
                leading_identifier_kind(p, &e.expression, Precedence::Exponentiation, ctx)
            }
        }
        Expression::TSSatisfiesExpression(e) => {
            if precedence >= Precedence::Compare {
                LeadingIdent::None
            } else {
                leading_identifier_kind(p, &e.expression, Precedence::Exponentiation, ctx)
            }
        }
        Expression::TSNonNullExpression(e) => {
            leading_identifier_kind(p, &e.expression, Precedence::Postfix, ctx)
        }
        Expression::TSInstantiationExpression(e) => {
            if precedence > Precedence::Conditional {
                LeadingIdent::None
            } else {
                leading_identifier_kind(p, &e.expression, Precedence::Postfix, ctx)
            }
        }
        _ => LeadingIdent::None,
    }
}

fn classify_literal_export_value(
    p: &Codegen<'_>,
    expr: &Expression<'_>,
    ctx: Context,
) -> LiteralExportValueKind {
    match expr.without_parentheses() {
        Expression::Identifier(id) => {
            if p.get_identifier_reference_name(id).is_ascii() {
                LiteralExportValueKind::Ascii
            } else {
                LiteralExportValueKind::Escaped
            }
        }
        Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_)
        | Expression::ThisExpression(_) => LiteralExportValueKind::Ascii,
        Expression::NumericLiteral(n) if n.value.is_nan() && !ctx.contains(Context::TYPESCRIPT) => {
            LiteralExportValueKind::Ascii
        }
        _ => match leading_identifier_kind(p, expr, Precedence::Comma, Context::empty()) {
            LeadingIdent::Ascii => LiteralExportValueKind::TerminalAscii,
            LeadingIdent::Escaped => LiteralExportValueKind::TerminalEscaped,
            LeadingIdent::None => LiteralExportValueKind::Other,
        },
    }
}

fn push_unique_hint_key<'a>(keys: &mut Vec<HintKey<'a>>, key: HintKey<'a>) {
    let target = key.as_js_str();
    if !keys.iter().any(|existing| existing.as_js_str() == target) {
        keys.push(key);
    }
}

fn push_unique_reexport<'a>(reexports: &mut Vec<JSStr<'a>>, specifier: JSStr<'a>) {
    if !reexports.contains(&specifier) {
        reexports.push(specifier);
    }
}

fn print_hint_object(
    p: &mut Codegen<'_>,
    reexports: &[JSStr<'_>],
    hint_keys: &[HintKey<'_>],
    include_reexports: bool,
) {
    p.print_str("0");
    p.print_soft_space();
    p.print_str("&&");
    p.print_soft_space();
    p.print_str("(module.exports");
    p.print_soft_space();
    p.print_ascii_byte(b'=');
    p.print_soft_space();
    p.print_ascii_byte(b'{');
    p.print_soft_space();
    let mut first = true;
    if include_reexports {
        for &specifier in reexports {
            if !first {
                p.print_comma();
                p.print_soft_space();
            }
            first = false;
            p.print_str("...require(");
            p.print_string_impl(specifier, false);
            p.print_ascii_byte(b')');
        }
    }
    for key in hint_keys {
        if !first {
            p.print_comma();
            p.print_soft_space();
        }
        first = false;
        key.print(p);
        p.print_colon();
        p.print_soft_space();
        p.print_str("null");
    }
    p.print_soft_space();
    p.print_str("})");
}

/// Under `ascii_only`, preserve `cjs-module-lexer` named exports and
/// `...require("...")` re-exports for `module.exports = { ... }`:
///
/// - Quotes non-ASCII `StaticIdentifier` property/method keys visited by
///   `tryParseLiteralExports` so they remain detectable (and do not produce
///   truncated phantom export names on older `cjs-module-lexer` versions).
/// - When an escaped value identifier, escaped spread identifier, non-ASCII
///   method, or escaped leading identifier in a compound value would cause
///   `tryParseLiteralExports` to lose exports, prepends an unreachable
///   `0 && (module.exports = { ... }), ` hint before the real assignment.
/// - When a `...require("...")` re-export follows a break point, emits the
///   hint after the real assignment via `(module.exports = { ... }) || 0 && (module.exports = { ... })`
///   instead (because every object literal is truthy, `||` always short-circuits
///   and returns the exact assigned object while keeping the hint after the
///   real assignment's `clearReexports()`).
#[cold]
pub fn try_print_exports_object_assignment(
    p: &mut Codegen<'_>,
    assign: &AssignmentExpression<'_>,
    precedence: Precedence,
    ctx: Context,
) -> bool {
    if assign.operator != AssignmentOperator::Assign || !is_module_exports_target(p, &assign.left) {
        return false;
    }
    let Expression::ObjectExpression(obj) = &assign.right else {
        return false;
    };
    if obj.properties.is_empty() {
        return false;
    }

    let mut has_non_ascii_key = false;
    let mut quote_end = 0usize;
    let mut broken = false;
    let mut needs_hint = false;
    let mut has_post_break_reexport = false;
    let mut hint_keys: Vec<HintKey<'_>> = Vec::new();
    let mut reexports: Vec<JSStr<'_>> = Vec::new();

    for (idx, item) in obj.properties.iter().enumerate() {
        match item {
            ObjectPropertyKind::ObjectProperty(prop) => {
                let key = match &prop.key {
                    PropertyKey::StaticIdentifier(id) => {
                        if !broken && !id.name.is_ascii() {
                            has_non_ascii_key = true;
                            quote_end = idx + 1;
                        }
                        HintKey::Identifier(id.name.as_str())
                    }
                    PropertyKey::StaticStringLiteral(str_lit) => HintKey::String(str_lit.value),
                    _ => break,
                };
                match classify_literal_export_value(p, &prop.value, ctx) {
                    LiteralExportValueKind::Ascii => {
                        if broken {
                            needs_hint = true;
                            push_unique_hint_key(&mut hint_keys, key);
                        }
                    }
                    LiteralExportValueKind::Escaped => {
                        needs_hint = true;
                        broken = true;
                        push_unique_hint_key(&mut hint_keys, key);
                    }
                    LiteralExportValueKind::TerminalAscii => {
                        if broken {
                            needs_hint = true;
                            push_unique_hint_key(&mut hint_keys, key);
                        }
                        break;
                    }
                    LiteralExportValueKind::TerminalEscaped => {
                        needs_hint = true;
                        push_unique_hint_key(&mut hint_keys, key);
                        break;
                    }
                    LiteralExportValueKind::Other => {
                        break;
                    }
                }
            }
            ObjectPropertyKind::SpreadProperty(spread) => {
                if let Expression::CallExpression(call) = spread.argument.without_parentheses()
                    && let Some(specifier) = call.common_js_require()
                {
                    if broken {
                        has_post_break_reexport = true;
                        needs_hint = true;
                    }
                    push_unique_reexport(&mut reexports, specifier.value);
                    continue;
                }
                match classify_literal_export_value(p, &spread.argument, ctx) {
                    LiteralExportValueKind::Ascii => {}
                    LiteralExportValueKind::Escaped => {
                        broken = true;
                    }
                    LiteralExportValueKind::TerminalAscii
                    | LiteralExportValueKind::TerminalEscaped
                    | LiteralExportValueKind::Other => {
                        break;
                    }
                }
            }
            ObjectPropertyKind::MethodProperty(method) => {
                if method.kind == ObjectMethodKind::Method
                    && !method.value.r#async
                    && !method.value.generator
                    && let PropertyKey::StaticIdentifier(id) = &method.key
                {
                    if !id.name.is_ascii() {
                        if !broken {
                            has_non_ascii_key = true;
                            quote_end = idx + 1;
                        }
                        needs_hint = true;
                        push_unique_hint_key(&mut hint_keys, HintKey::Identifier(id.name.as_str()));
                    } else if broken {
                        needs_hint = true;
                        push_unique_hint_key(&mut hint_keys, HintKey::Identifier(id.name.as_str()));
                    }
                }
                // `cjs-module-lexer` stops at `(` after a method name.
                break;
            }
        }
    }

    if !has_non_ascii_key && !needs_hint {
        return false;
    }

    if needs_hint && has_post_break_reexport {
        // Wrap at `Conditional` and above so `||` is parenthesized even when
        // it appears as the left operand of `??` (where `BinaryExpressionVisitor`
        // passes `lower_precedence(NullishCoalescing) == Conditional`), as well
        // as on the right of `??`, in `||`/`&&`/binary/unary/member contexts.
        let wrap = precedence >= Precedence::Conditional;
        let assign_ctx = ctx.and_forbid_in(false).and_forbid_call(false);
        p.wrap(wrap, |p| {
            p.print_ascii_byte(b'(');
            p.add_source_mapping(assign.span);
            assign.left.print(p, assign_ctx);
            p.print_soft_space();
            p.print_ascii_byte(b'=');
            p.print_soft_space();
            if has_non_ascii_key {
                print_exports_object_expression(p, obj, assign_ctx, quote_end);
            } else {
                assign.right.print_expr(p, Precedence::Comma, assign_ctx);
            }
            p.print_ascii_byte(b')');
            p.print_soft_space();
            p.print_str("||");
            p.print_soft_space();
            print_hint_object(p, &reexports, &hint_keys, true);
        });
    } else if needs_hint {
        let wrap = precedence >= Precedence::Comma;
        let inner_ctx = if wrap {
            ctx.and_forbid_in(false).and_forbid_call(false)
        } else {
            ctx.and_forbid_call(false)
        };
        p.wrap(wrap, |p| {
            p.print_space_before_identifier();
            print_hint_object(p, &reexports, &hint_keys, false);
            p.print_comma();
            p.print_soft_space();

            p.add_source_mapping(assign.span);
            assign.left.print(p, inner_ctx);
            p.print_soft_space();
            p.print_ascii_byte(b'=');
            p.print_soft_space();
            if has_non_ascii_key {
                print_exports_object_expression(p, obj, inner_ctx, quote_end);
            } else {
                assign.right.print_expr(p, Precedence::Comma, inner_ctx);
            }
        });
    } else {
        p.wrap(precedence >= assign.precedence(), |p| {
            p.add_source_mapping(assign.span);
            assign.left.print(p, ctx);
            p.print_soft_space();
            p.print_ascii_byte(b'=');
            p.print_soft_space();
            print_exports_object_expression(p, obj, ctx, quote_end);
        });
    }

    true
}

fn print_exports_object_expression(
    p: &mut Codegen<'_>,
    obj: &ObjectExpression<'_>,
    ctx: Context,
    quote_end: usize,
) {
    print_object_with(p, obj, |p, i, item| {
        if i < quote_end {
            match item {
                ObjectPropertyKind::ObjectProperty(prop)
                    if matches!(
                        &prop.key,
                        PropertyKey::StaticIdentifier(id) if !id.name.is_ascii()
                    ) =>
                {
                    print_quoted_object_property(p, prop);
                    return;
                }
                ObjectPropertyKind::MethodProperty(method)
                    if matches!(
                        &method.key,
                        PropertyKey::StaticIdentifier(id) if !id.name.is_ascii()
                    ) =>
                {
                    print_quoted_method_property(p, method, ctx);
                    return;
                }
                _ => {}
            }
        }
        item.print(p, ctx);
    });
}

fn print_quoted_object_property(p: &mut Codegen<'_>, prop: &ObjectProperty<'_>) {
    if matches!(prop.value, Expression::FunctionExpression(_)) {
        p.add_source_mapping(prop.span);
    }
    if let PropertyKey::StaticIdentifier(key) = &prop.key {
        p.print_property_key_annotation(key.span.start);
        p.add_source_mapping_for_name(key.span, &key.name);
        p.print_string_impl(JSStr::from(key.name.as_str()), false);
    }
    p.print_colon();
    p.print_soft_space();
    p.print_leading_comments_before_expression(&prop.value);
    prop.value.print_expr(p, Precedence::Comma, Context::empty());
}

fn print_quoted_method_property(
    p: &mut Codegen<'_>,
    method: &ObjectMethodProperty<'_>,
    ctx: Context,
) {
    let func = &method.value;
    p.add_source_mapping(method.span);
    if let PropertyKey::StaticIdentifier(key) = &method.key {
        p.print_property_key_annotation(key.span.start);
        p.add_source_mapping_for_name(key.span, &key.name);
        p.print_string_impl(JSStr::from(key.name.as_str()), false);
    }
    if let Some(type_parameters) = &func.type_parameters {
        type_parameters.print(p, ctx);
    }
    p.print_ascii_byte(b'(');
    if let Some(this_param) = &func.this_param {
        this_param.print(p, ctx);
        if !func.params.is_empty() || func.params.rest.is_some() {
            p.print_ascii_byte(b',');
            p.print_soft_space();
        }
    }
    func.params.print(p, ctx);
    p.print_ascii_byte(b')');
    if let Some(return_type) = &func.return_type {
        p.print_colon();
        p.print_soft_space();
        return_type.print(p, ctx);
    }
    if let Some(body) = &func.body {
        p.print_soft_space();
        body.print(p, ctx);
    }
}

/// Print `"default"` / `"__esModule"` as a plain string literal when they
/// appear as an operand of an equality comparison, so `cjs-module-lexer` can
/// recognise the re-export filter emitted by Babel / TypeScript / Rollup:
///
/// ```js
/// Object.keys(mod).forEach(function (key) {
///   if (key === "default" || key === "__esModule") return;
///   ...
/// });
/// ```
#[inline]
pub fn try_print_equality_string(
    p: &mut Codegen,
    operator: BinaryishOperator,
    operand: &Expression,
) -> bool {
    if !p.options.minify {
        return false;
    }
    let BinaryishOperator::Binary(op) = operator else {
        return false;
    };
    if !op.is_equality() {
        return false;
    }
    let Expression::StringLiteral(str_lit) = operand else {
        return false;
    };
    if !matches!(str_lit.value.as_str(), Some("default" | "__esModule")) {
        return false;
    }
    p.print_string_literal(str_lit, false);
    true
}
