use oxc_ast::{
    AstKind,
    ast::{
        AssignmentOperator, BinaryExpression, BinaryOperator, BindingPattern, CallExpression,
        Expression, ObjectPropertyKind, RegExpFlags, RegExpLiteral, TSLiteral, TSType, TSTypeName,
        UnaryOperator, VariableDeclarationKind,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_ecmascript::{
    GlobalContext,
    side_effects::{MayHaveSideEffects, MayHaveSideEffectsContext, PropertyReadSideEffects},
};
use oxc_macros::declare_oxc_lint;
use oxc_regular_expression::ast::{BoundaryAssertionKind, Term};
use oxc_semantic::{IsGlobalReference, SymbolId};
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    ast_util::{could_be_asi_hazard, iter_outer_expressions, outermost_paren_parent},
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    rule::Rule,
    utils::{is_same_expression, pad_fix_with_token_boundary},
};

fn starts_with(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer String#startsWith over a regex with a caret.").with_label(span)
}

fn ends_with(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer String#endsWith over a regex with a dollar sign.").with_label(span)
}

fn starts_with_index_of(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer `String#startsWith()` over `String#indexOf() === 0`.")
        .with_help("Replace with `String#startsWith()`.")
        .with_label(span)
}

fn starts_with_slice(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer `String#startsWith()` over comparing a string slice.")
        .with_help("Replace with `String#startsWith()`.")
        .with_label(span)
}

fn ends_with_slice(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer `String#endsWith()` over comparing a string slice.")
        .with_help("Replace with `String#endsWith()`.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferStringStartsEndsWith;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Prefer [`String#startsWith()`](https://developer.mozilla.org/en/docs/Web/JavaScript/Reference/Global_Objects/String/startsWith) and [`String#endsWith()`](https://developer.mozilla.org/en/docs/Web/JavaScript/Reference/Global_Objects/String/endsWith) over using a regex with `/^foo/` or `/foo$/`, `String#indexOf() === 0`, or comparing a `String#slice()` result.
    ///
    /// ::: warning
    /// This rule is deprecated. Prefer the type-aware [`typescript/prefer-string-starts-ends-with`](https://oxc.rs/docs/guide/usage/linter/rules/typescript/prefer-string-starts-ends-with.html) rule instead.
    /// :::
    ///
    /// ### Why is this bad?
    ///
    /// Using `String#startsWith()` and `String#endsWith()` is more readable and performant as it does not need to parse a regex or allocate a sliced substring.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// const foo = "hello";
    /// /^abc/.test(foo);
    /// foo.indexOf("abc") === 0;
    /// foo.slice(0, 3) === "abc";
    /// foo.slice(-3) === "llo";
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// const foo = "hello";
    /// foo.startsWith("abc");
    /// foo.endsWith("llo");
    /// ```
    PreferStringStartsEndsWith,
    unicorn,
    correctness,
    recommended,
    conditional_fix_suggestion,
    version = "0.0.18",
    short_description = "Prefer `String#startsWith()` and `String#endsWith()` over `RegExp#test()`, `indexOf()`, and `slice()`.",
);

impl Rule for PreferStringStartsEndsWith {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        match node.kind() {
            AstKind::RegExpLiteral(regex) => check_regex_test(node, regex, ctx),
            AstKind::BinaryExpression(binary_expr) => {
                check_binary_expression(node, binary_expr, ctx);
            }
            _ => {}
        }
    }
}

fn check_regex_test<'a>(node: &AstNode<'a>, regex: &RegExpLiteral<'a>, ctx: &LintContext<'a>) {
    let Some(member_node) = outermost_paren_parent(node, ctx) else {
        return;
    };
    let AstKind::StaticMemberExpression(member_expr) = member_node.kind() else {
        return;
    };
    if member_expr.property.name != "test" {
        return;
    }
    let Some(AstKind::CallExpression(call_expr)) =
        iter_outer_expressions(ctx.nodes(), member_node.id())
            .find(|kind| !matches!(kind, AstKind::ChainExpression(_)))
    else {
        return;
    };
    if call_expr.optional
        || call_expr.callee.get_member_expr().is_none_or(|callee| callee.span() != member_expr.span)
    {
        return;
    }

    let Some(err_kind) = check_regex(regex) else {
        return;
    };

    match err_kind {
        ErrorKind::StartsWith(_) => {
            ctx.diagnostic_with_fix(starts_with(member_expr.span()), |fixer| {
                do_fix(fixer, err_kind, call_expr)
            });
        }
        ErrorKind::EndsWith(_) => {
            ctx.diagnostic_with_fix(ends_with(member_expr.span()), |fixer| {
                do_fix(fixer, err_kind, call_expr)
            });
        }
    }
}

fn check_binary_expression<'a>(
    node: &AstNode<'a>,
    binary_expr: &'a BinaryExpression<'a>,
    ctx: &LintContext<'a>,
) {
    if !matches!(
        binary_expr.operator,
        BinaryOperator::StrictEquality
            | BinaryOperator::StrictInequality
            | BinaryOperator::Equality
            | BinaryOperator::Inequality
    ) {
        return;
    }

    let is_negated = matches!(
        binary_expr.operator,
        BinaryOperator::StrictInequality | BinaryOperator::Inequality
    );

    if check_index_of_comparison(node, binary_expr, is_negated, ctx) {
        return;
    }

    check_slice_comparison(node, binary_expr, is_negated, ctx);
}

fn check_index_of_comparison<'a>(
    node: &AstNode<'a>,
    binary_expr: &'a BinaryExpression<'a>,
    is_negated: bool,
    ctx: &LintContext<'a>,
) -> bool {
    let (target, search_arg) = if let Some((target, search_arg)) =
        extract_single_arg_method_call(&binary_expr.left, "indexOf")
        && is_zero_literal(&binary_expr.right)
    {
        (target, search_arg)
    } else if let Some((target, search_arg)) =
        extract_single_arg_method_call(&binary_expr.right, "indexOf")
        && is_zero_literal(&binary_expr.left)
    {
        (target, search_arg)
    } else {
        return false;
    };

    if !is_string_expression(target, ctx) {
        return false;
    }

    let diagnostic = starts_with_index_of(binary_expr.span);
    if !is_string_expression(search_arg, ctx)
        || has_comments_outside_operands(binary_expr.span, target.span(), search_arg.span(), ctx)
    {
        ctx.diagnostic(diagnostic);
        return true;
    }

    ctx.diagnostic_with_fix(diagnostic, |fixer| {
        build_binary_replacement_fix(
            fixer,
            node,
            BinaryReplacement {
                replace_span: binary_expr.span,
                target,
                search_arg,
                method: "startsWith",
                is_negated,
            },
            ctx,
        )
    });
    true
}

#[derive(Clone, Copy)]
enum SliceMethod {
    StartsWith,
    EndsWith,
}

impl SliceMethod {
    const fn name(self) -> &'static str {
        match self {
            Self::StartsWith => "startsWith",
            Self::EndsWith => "endsWith",
        }
    }
}

fn check_slice_comparison<'a>(
    node: &AstNode<'a>,
    binary_expr: &'a BinaryExpression<'a>,
    is_negated: bool,
    ctx: &LintContext<'a>,
) {
    let (slice_call, target, search_arg, slice_on_right) =
        if let Some((call, target)) = extract_slice_method_call(&binary_expr.left) {
            (call, target, &binary_expr.right, false)
        } else if let Some((call, target)) = extract_slice_method_call(&binary_expr.right) {
            (call, target, &binary_expr.left, true)
        } else {
            return;
        };

    if !is_string_expression(target, ctx) || !is_string_expression(search_arg, ctx) {
        return;
    }

    let Some((method, used_search_length)) = get_slice_method(slice_call, search_arg, ctx) else {
        return;
    };

    let diagnostic = match method {
        SliceMethod::StartsWith => starts_with_slice(binary_expr.span),
        SliceMethod::EndsWith => ends_with_slice(binary_expr.span),
    };

    if has_comments_outside_operands(binary_expr.span, target.span(), search_arg.span(), ctx) {
        ctx.diagnostic(diagnostic);
        return;
    }

    // Replacing `search === target.slice(...)` with `target.startsWith(search)` reverses
    // evaluation order of both operands, and drops the second evaluation of `search` when
    // the slice bound came from `search.length`.
    let se_ctx = PreferStringStartsEndsWithSideEffectsContext { ctx };
    let reordered_has_side_effect = slice_on_right
        && (target.may_have_side_effects(&se_ctx) || search_arg.may_have_side_effects(&se_ctx));
    let search_has_side_effect = used_search_length && search_arg.may_have_side_effects(&se_ctx);
    let fix_kind = if reordered_has_side_effect || search_has_side_effect {
        FixKind::Suggestion
    } else {
        FixKind::Fix
    };

    ctx.diagnostic_with_fix_of_kind(diagnostic, fix_kind, |fixer| {
        build_binary_replacement_fix(
            fixer,
            node,
            BinaryReplacement {
                replace_span: binary_expr.span,
                target,
                search_arg,
                method: method.name(),
                is_negated,
            },
            ctx,
        )
    });
}

fn extract_single_arg_method_call<'a>(
    expr: &'a Expression<'a>,
    method_name: &str,
) -> Option<(&'a Expression<'a>, &'a Expression<'a>)> {
    let Expression::CallExpression(call_expr) = expr.without_parentheses() else {
        return None;
    };
    if call_expr.optional || call_expr.arguments.len() != 1 {
        return None;
    }
    let Expression::StaticMemberExpression(member_expr) = &call_expr.callee else {
        return None;
    };
    if member_expr.optional || member_expr.property.name != method_name {
        return None;
    }
    let arg_expr = call_expr.arguments[0].as_expression()?;
    Some((&member_expr.object, arg_expr))
}

fn extract_slice_method_call<'a>(
    expr: &'a Expression<'a>,
) -> Option<(&'a CallExpression<'a>, &'a Expression<'a>)> {
    let Expression::CallExpression(call_expr) = expr.without_parentheses() else {
        return None;
    };
    if call_expr.optional || !(1..=2).contains(&call_expr.arguments.len()) {
        return None;
    }
    if call_expr.arguments.iter().any(|arg| arg.as_expression().is_none()) {
        return None;
    }
    let Expression::StaticMemberExpression(member_expr) = &call_expr.callee else {
        return None;
    };
    if member_expr.optional || member_expr.property.name != "slice" {
        return None;
    }
    Some((call_expr, &member_expr.object))
}

fn is_zero_literal(expr: &Expression<'_>) -> bool {
    matches!(expr.without_parentheses(), Expression::NumericLiteral(lit) if lit.value == 0.0)
}

fn get_numeric_literal_value(expr: &Expression<'_>) -> Option<f64> {
    match expr.without_parentheses() {
        Expression::NumericLiteral(lit) => Some(lit.value),
        Expression::UnaryExpression(unary) if unary.operator == UnaryOperator::UnaryNegation => {
            match unary.argument.without_parentheses() {
                Expression::NumericLiteral(lit) => Some(-lit.value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn is_matching_length_property(
    expr: &Expression<'_>,
    search_arg: &Expression<'_>,
    ctx: &LintContext<'_>,
) -> bool {
    let Expression::StaticMemberExpression(member_expr) = expr.without_parentheses() else {
        return false;
    };
    if member_expr.optional || member_expr.property.name != "length" {
        return false;
    }
    is_same_reference(&member_expr.object, search_arg, ctx)
}

fn is_matching_negative_length_property(
    expr: &Expression<'_>,
    search_arg: &Expression<'_>,
    ctx: &LintContext<'_>,
) -> bool {
    let Expression::UnaryExpression(unary) = expr.without_parentheses() else {
        return false;
    };
    unary.operator == UnaryOperator::UnaryNegation
        && is_matching_length_property(&unary.argument, search_arg, ctx)
}

fn is_same_reference(left: &Expression<'_>, right: &Expression<'_>, ctx: &LintContext<'_>) -> bool {
    let left = left.without_parentheses();
    let right = right.without_parentheses();
    if let (Expression::Identifier(l), Expression::Identifier(r)) = (left, right) {
        let l_sym = ctx.scoping().get_reference(l.reference_id()).symbol_id();
        let r_sym = ctx.scoping().get_reference(r.reference_id()).symbol_id();
        return l.name == r.name && l_sym == r_sym;
    }
    is_same_expression(left, right, ctx)
}

fn get_slice_method<'a>(
    slice_call: &CallExpression<'a>,
    search_arg: &Expression<'a>,
    ctx: &LintContext<'a>,
) -> Option<(SliceMethod, bool)> {
    let first_arg = slice_call.arguments[0].as_expression()?;
    let search_len = get_static_string_utf16_len(search_arg, ctx);

    if slice_call.arguments.len() == 2 {
        let second_arg = slice_call.arguments[1].as_expression()?;
        if !is_zero_literal(first_arg) {
            return None;
        }
        let matches_static = search_len.is_some_and(|len| {
            #[expect(clippy::cast_precision_loss)]
            let expected = len as f64;
            get_numeric_literal_value(second_arg) == Some(expected)
        });
        if matches_static {
            return Some((SliceMethod::StartsWith, false));
        }
        if is_matching_length_property(second_arg, search_arg, ctx) {
            return Some((SliceMethod::StartsWith, true));
        }
        return None;
    }

    if slice_call.arguments.len() == 1
        && let Some(len) = search_len
        && len > 0
    {
        #[expect(clippy::cast_precision_loss)]
        let expected = -(len as f64);
        if get_numeric_literal_value(first_arg) == Some(expected) {
            return Some((SliceMethod::EndsWith, false));
        }
        if is_matching_negative_length_property(first_arg, search_arg, ctx) {
            return Some((SliceMethod::EndsWith, true));
        }
    }

    None
}

fn has_comments_outside_operands(
    outer_span: Span,
    target_span: Span,
    search_span: Span,
    ctx: &LintContext<'_>,
) -> bool {
    let (first, second) = if target_span.start <= search_span.start {
        (target_span, search_span)
    } else {
        (search_span, target_span)
    };
    ctx.has_comments_between(Span::new(outer_span.start, first.start))
        || ctx.has_comments_between(Span::new(first.end, second.start))
        || ctx.has_comments_between(Span::new(second.end, outer_span.end))
}

fn is_at_expression_statement_start(node: &AstNode<'_>, ctx: &LintContext<'_>) -> bool {
    let node_start = node.span().start;
    for ancestor in ctx.nodes().ancestors(node.id()) {
        match ancestor.kind() {
            AstKind::ExpressionStatement(stmt) => return stmt.span.start == node_start,
            AstKind::ExportDefaultDeclaration(decl) => {
                return decl.declaration.span().start == node_start;
            }
            AstKind::ArrowFunctionExpression(arrow)
                if !matches!(arrow.body, oxc_ast::ast::ArrowFunctionBody::FunctionBody(_)) =>
            {
                return arrow.body.span().start == node_start;
            }
            AstKind::BinaryExpression(_)
            | AstKind::LogicalExpression(_)
            | AstKind::ConditionalExpression(_)
            | AstKind::SequenceExpression(_)
            | AstKind::TSAsExpression(_)
            | AstKind::TSSatisfiesExpression(_)
            | AstKind::TSNonNullExpression(_) => {
                if ancestor.span().start != node_start {
                    return false;
                }
            }
            _ => return false,
        }
    }
    false
}

fn starts_with_ambiguous_statement_token(expr: &Expression<'_>) -> bool {
    match expr {
        Expression::ObjectExpression(_)
        | Expression::FunctionExpression(_)
        | Expression::ClassExpression(_) => true,
        Expression::StaticMemberExpression(m) => starts_with_ambiguous_statement_token(&m.object),
        Expression::ComputedMemberExpression(m) => starts_with_ambiguous_statement_token(&m.object),
        Expression::PrivateFieldExpression(m) => starts_with_ambiguous_statement_token(&m.object),
        Expression::CallExpression(c) => starts_with_ambiguous_statement_token(&c.callee),
        Expression::ChainExpression(c) => match &c.expression {
            oxc_ast::ast::ChainElement::CallExpression(call) => {
                starts_with_ambiguous_statement_token(&call.callee)
            }
            oxc_ast::ast::ChainElement::TSNonNullExpression(non_null) => {
                starts_with_ambiguous_statement_token(&non_null.expression)
            }
            oxc_ast::ast::ChainElement::StaticMemberExpression(m) => {
                starts_with_ambiguous_statement_token(&m.object)
            }
            oxc_ast::ast::ChainElement::ComputedMemberExpression(m) => {
                starts_with_ambiguous_statement_token(&m.object)
            }
            oxc_ast::ast::ChainElement::PrivateFieldExpression(m) => {
                starts_with_ambiguous_statement_token(&m.object)
            }
        },
        Expression::TSNonNullExpression(e) => starts_with_ambiguous_statement_token(&e.expression),
        Expression::TSAsExpression(e) => starts_with_ambiguous_statement_token(&e.expression),
        Expression::TSSatisfiesExpression(e) => {
            starts_with_ambiguous_statement_token(&e.expression)
        }
        _ => false,
    }
}

struct BinaryReplacement<'a> {
    replace_span: Span,
    target: &'a Expression<'a>,
    search_arg: &'a Expression<'a>,
    method: &'static str,
    is_negated: bool,
}

fn build_binary_replacement_fix<'a>(
    fixer: RuleFixer<'_, 'a>,
    node: &AstNode<'a>,
    rep: BinaryReplacement<'a>,
    ctx: &LintContext<'a>,
) -> RuleFix {
    let raw_target = ctx.source_range(rep.target.span());
    let needs_target_parens = !rep.is_negated
        && !matches!(rep.target, Expression::ParenthesizedExpression(_))
        && starts_with_ambiguous_statement_token(rep.target)
        && is_at_expression_statement_start(node, ctx);

    let search_text = ctx.source_range(rep.search_arg.span());
    let mut replacement = String::with_capacity(raw_target.len() + search_text.len() + 20);
    if rep.is_negated {
        replacement.push('!');
    }
    if needs_target_parens {
        replacement.push('(');
        replacement.push_str(raw_target);
        replacement.push(')');
    } else {
        replacement.push_str(raw_target);
    }
    replacement.push('.');
    replacement.push_str(rep.method);
    replacement.push('(');
    replacement.push_str(search_text);
    replacement.push(')');

    if replacement.starts_with(['(', '[', '`', '/', '+', '-']) && could_be_asi_hazard(node, ctx) {
        replacement.insert(0, ';');
    }

    pad_fix_with_token_boundary(ctx.source_text(), rep.replace_span, &mut replacement);
    fixer.replace(rep.replace_span, replacement)
}

const STRING_RETURNING_METHODS: &[&str] = &[
    "charAt",
    "concat",
    "normalize",
    "padEnd",
    "padStart",
    "repeat",
    "slice",
    "substring",
    "toLocaleLowerCase",
    "toLocaleUpperCase",
    "toLowerCase",
    "toString",
    "toUpperCase",
    "toWellFormed",
    "trim",
    "trimEnd",
    "trimStart",
    "valueOf",
];

const DATE_STRING_RETURNING_METHODS: &[&str] = &[
    "toDateString",
    "toISOString",
    "toLocaleDateString",
    "toLocaleString",
    "toLocaleTimeString",
    "toString",
    "toTimeString",
    "toUTCString",
];

const GLOBAL_STRING_FUNCTIONS: &[&str] = &[
    "String",
    "Date",
    "encodeURI",
    "encodeURIComponent",
    "decodeURI",
    "decodeURIComponent",
    "atob",
    "btoa",
];

fn is_string_expression<'a>(expr: &Expression<'a>, ctx: &LintContext<'a>) -> bool {
    let mut visited = Vec::new();
    is_string_expression_inner(expr, ctx, &mut visited)
}

fn is_string_expression_inner<'a>(
    expr: &Expression<'a>,
    ctx: &LintContext<'a>,
    visited: &mut Vec<SymbolId>,
) -> bool {
    match expr.without_parentheses() {
        Expression::StringLiteral(_) | Expression::TemplateLiteral(_) => true,
        Expression::UnaryExpression(unary) => unary.operator == UnaryOperator::Typeof,
        Expression::TaggedTemplateExpression(tagged) => {
            is_static_global_member(&tagged.tag, "String", &["raw"], ctx)
        }
        Expression::TSAsExpression(as_expr) => {
            is_string_ts_type(&as_expr.type_annotation, ctx, visited)
        }
        Expression::TSTypeAssertion(assertion) => {
            is_string_ts_type(&assertion.type_annotation, ctx, visited)
        }
        Expression::TSSatisfiesExpression(sat) => {
            is_string_ts_type(&sat.type_annotation, ctx, visited)
                || is_string_expression_inner(&sat.expression, ctx, visited)
        }
        Expression::TSNonNullExpression(non_null) => {
            is_string_expression_inner(&non_null.expression, ctx, visited)
        }
        Expression::SequenceExpression(seq) => seq
            .expressions
            .last()
            .is_some_and(|last| is_string_expression_inner(last, ctx, visited)),
        Expression::ConditionalExpression(cond) => {
            is_string_expression_inner(&cond.consequent, ctx, visited)
                && is_string_expression_inner(&cond.alternate, ctx, visited)
        }
        Expression::BinaryExpression(bin) => {
            bin.operator == BinaryOperator::Addition
                && (is_string_expression_inner(&bin.left, ctx, visited)
                    || is_string_expression_inner(&bin.right, ctx, visited))
        }
        Expression::AssignmentExpression(assign) => match assign.operator {
            AssignmentOperator::Assign | AssignmentOperator::Addition => {
                is_string_expression_inner(&assign.right, ctx, visited)
            }
            _ => false,
        },
        Expression::StaticMemberExpression(member) if !member.optional => {
            if matches!(member.property.name.as_str(), "source" | "flags")
                && is_regexp_expression(&member.object, ctx)
            {
                return true;
            }
            if let Expression::ObjectExpression(obj) = member.object.without_parentheses() {
                let prop_name = member.property.name.as_str();
                for prop in obj.properties.iter().rev() {
                    match prop {
                        ObjectPropertyKind::ObjectProperty(p) => {
                            let Some(name) = p.key.static_name() else {
                                return false;
                            };
                            if name.as_str() == Some(prop_name) {
                                return is_string_expression_inner(&p.value, ctx, visited);
                            }
                        }
                        ObjectPropertyKind::MethodProperty(m) => {
                            if m.key
                                .static_name()
                                .is_none_or(|name| name.as_str() == Some(prop_name))
                            {
                                return false;
                            }
                        }
                        ObjectPropertyKind::SpreadProperty(_) => return false,
                    }
                }
            }
            false
        }
        Expression::CallExpression(call) if !call.optional => {
            is_string_call_expression(call, ctx, visited)
        }
        Expression::Identifier(ident) => {
            let Some(symbol_id) = ctx.scoping().get_reference(ident.reference_id()).symbol_id()
            else {
                return false;
            };
            if visited.contains(&symbol_id) {
                return false;
            }
            visited.push(symbol_id);
            let result = is_string_symbol(symbol_id, ctx, visited);
            visited.pop();
            result
        }
        _ => false,
    }
}

fn is_string_call_expression<'a>(
    call: &CallExpression<'a>,
    ctx: &LintContext<'a>,
    visited: &mut Vec<SymbolId>,
) -> bool {
    match call.callee.without_parentheses() {
        Expression::Identifier(ident) => {
            GLOBAL_STRING_FUNCTIONS.contains(&ident.name.as_str())
                && ident.is_global_reference(ctx.scoping())
        }
        Expression::StaticMemberExpression(member) if !member.optional => {
            let method = member.property.name.as_str();
            if is_static_global_member(
                &call.callee,
                "String",
                &["fromCharCode", "fromCodePoint", "raw"],
                ctx,
            ) {
                return true;
            }
            if method == "join"
                && matches!(member.object.without_parentheses(), Expression::ArrayExpression(_))
            {
                return true;
            }
            if DATE_STRING_RETURNING_METHODS.contains(&method)
                && is_date_expression(&member.object, ctx)
            {
                return true;
            }
            STRING_RETURNING_METHODS.contains(&method)
                && is_string_expression_inner(&member.object, ctx, visited)
        }
        _ => false,
    }
}

fn is_static_global_member(
    expr: &Expression<'_>,
    object_name: &str,
    property_names: &[&str],
    ctx: &LintContext<'_>,
) -> bool {
    let Expression::StaticMemberExpression(member) = expr.without_parentheses() else {
        return false;
    };
    if member.optional || !property_names.contains(&member.property.name.as_str()) {
        return false;
    }
    matches!(
        member.object.without_parentheses(),
        Expression::Identifier(ident)
            if ident.name == object_name && ident.is_global_reference(ctx.scoping())
    )
}

fn is_regexp_expression(expr: &Expression<'_>, ctx: &LintContext<'_>) -> bool {
    match expr.without_parentheses() {
        Expression::RegExpLiteral(_) => true,
        Expression::NewExpression(new_expr) => matches!(
            new_expr.callee.without_parentheses(),
            Expression::Identifier(ident)
                if ident.name == "RegExp" && ident.is_global_reference(ctx.scoping())
        ),
        Expression::CallExpression(call_expr) if !call_expr.optional => matches!(
            call_expr.callee.without_parentheses(),
            Expression::Identifier(ident)
                if ident.name == "RegExp" && ident.is_global_reference(ctx.scoping())
        ),
        _ => false,
    }
}

fn is_date_expression(expr: &Expression<'_>, ctx: &LintContext<'_>) -> bool {
    matches!(
        expr.without_parentheses(),
        Expression::NewExpression(new_expr)
            if matches!(
                new_expr.callee.without_parentheses(),
                Expression::Identifier(ident)
                    if ident.name == "Date" && ident.is_global_reference(ctx.scoping())
            )
    )
}

fn is_const_or_unmodified_var(
    symbol_id: SymbolId,
    decl_id: oxc_semantic::NodeId,
    ctx: &LintContext<'_>,
) -> bool {
    if !ctx.scoping().symbol_redeclarations(symbol_id).is_empty() {
        return false;
    }
    // Exclude `var` because hoisting/conditional init lets it be `undefined` at runtime.
    matches!(
        ctx.nodes().parent_kind(decl_id),
        AstKind::VariableDeclaration(var_decl)
            if var_decl.kind == VariableDeclarationKind::Const
                || (var_decl.kind == VariableDeclarationKind::Let
                    && ctx
                        .scoping()
                        .get_resolved_references(symbol_id)
                        .all(|r| !r.is_write()))
    )
}

fn is_string_symbol(
    symbol_id: SymbolId,
    ctx: &LintContext<'_>,
    visited: &mut Vec<SymbolId>,
) -> bool {
    let decl_id = ctx.scoping().symbol_declaration(symbol_id);
    match ctx.nodes().kind(decl_id) {
        AstKind::VariableDeclarator(decl) => {
            if !matches!(decl.id, BindingPattern::BindingIdentifier(_)) {
                return false;
            }
            if let Some(type_ann) = &decl.type_annotation {
                return is_string_ts_type(&type_ann.type_annotation, ctx, visited);
            }
            let Some(init) = &decl.init else {
                return false;
            };
            is_const_or_unmodified_var(symbol_id, decl_id, ctx)
                && is_string_expression_inner(init, ctx, visited)
        }
        AstKind::FormalParameter(param) => {
            if param.optional || !matches!(param.pattern, BindingPattern::BindingIdentifier(_)) {
                return false;
            }
            param
                .type_annotation
                .as_ref()
                .is_some_and(|ann| is_string_ts_type(&ann.type_annotation, ctx, visited))
        }
        _ => false,
    }
}

fn is_string_ts_type<'a>(
    ts_type: &TSType<'a>,
    ctx: &LintContext<'a>,
    visited: &mut Vec<SymbolId>,
) -> bool {
    match ts_type {
        TSType::TSStringKeyword(_) | TSType::TSTemplateLiteralType(_) => true,
        TSType::TSLiteralType(lit) => {
            matches!(lit.literal, TSLiteral::StringLiteral(_) | TSLiteral::TemplateLiteral(_))
        }
        TSType::TSParenthesizedType(paren) => {
            is_string_ts_type(&paren.type_annotation, ctx, visited)
        }
        TSType::TSUnionType(union) => {
            !union.types.is_empty()
                && union.types.iter().all(|ty| is_string_ts_type(ty, ctx, visited))
        }
        TSType::TSIntersectionType(inter) => {
            inter.types.iter().any(|ty| is_string_ts_type(ty, ctx, visited))
        }
        TSType::TSTypeReference(type_ref) if type_ref.type_arguments.is_none() => {
            let TSTypeName::IdentifierReference(ident) = &type_ref.type_name else {
                return false;
            };
            let Some(symbol_id) = ctx.scoping().get_reference(ident.reference_id()).symbol_id()
            else {
                return false;
            };
            if visited.contains(&symbol_id) {
                return false;
            }
            visited.push(symbol_id);
            let result = matches!(
                ctx.nodes().kind(ctx.scoping().symbol_declaration(symbol_id)),
                AstKind::TSTypeAliasDeclaration(alias)
                    if is_string_ts_type(&alias.type_annotation, ctx, visited)
            );
            visited.pop();
            result
        }
        _ => false,
    }
}

fn get_static_string_utf16_len<'a>(expr: &Expression<'a>, ctx: &LintContext<'a>) -> Option<usize> {
    let mut visited = Vec::new();
    get_static_string_utf16_len_inner(expr, ctx, &mut visited)
}

fn get_static_string_utf16_len_inner<'a>(
    expr: &Expression<'a>,
    ctx: &LintContext<'a>,
    visited: &mut Vec<SymbolId>,
) -> Option<usize> {
    match expr.without_parentheses() {
        Expression::StringLiteral(lit) => Some(lit.value.encode_utf16().count()),
        Expression::TemplateLiteral(template) => {
            let mut total = 0usize;
            for (idx, quasi) in template.quasis.iter().enumerate() {
                let cooked = quasi.value.cooked.as_ref()?;
                total = total.checked_add(cooked.encode_utf16().count())?;
                if let Some(sub_expr) = template.expressions.get(idx) {
                    total = total
                        .checked_add(get_static_string_utf16_len_inner(sub_expr, ctx, visited)?)?;
                }
            }
            Some(total)
        }
        Expression::BinaryExpression(bin) if bin.operator == BinaryOperator::Addition => {
            let left = get_static_string_utf16_len_inner(&bin.left, ctx, visited)?;
            let right = get_static_string_utf16_len_inner(&bin.right, ctx, visited)?;
            left.checked_add(right)
        }
        Expression::SequenceExpression(seq) => {
            let (last, rest) = seq.expressions.split_last()?;
            let se_ctx = PreferStringStartsEndsWithSideEffectsContext { ctx };
            if rest.iter().any(|e| e.may_have_side_effects(&se_ctx)) {
                return None;
            }
            get_static_string_utf16_len_inner(last, ctx, visited)
        }
        Expression::TSNonNullExpression(e) => {
            get_static_string_utf16_len_inner(&e.expression, ctx, visited)
        }
        Expression::TSSatisfiesExpression(e) => {
            get_static_string_utf16_len_inner(&e.expression, ctx, visited)
        }
        Expression::Identifier(ident) => {
            let symbol_id = ctx.scoping().get_reference(ident.reference_id()).symbol_id()?;
            if visited.contains(&symbol_id) {
                return None;
            }
            let decl_id = ctx.scoping().symbol_declaration(symbol_id);
            let AstKind::VariableDeclarator(decl) = ctx.nodes().kind(decl_id) else {
                return None;
            };
            if !matches!(decl.id, BindingPattern::BindingIdentifier(_)) {
                return None;
            }
            if let Some(type_ann) = &decl.type_annotation
                && !is_string_ts_type(&type_ann.type_annotation, ctx, visited)
            {
                return None;
            }
            let init = decl.init.as_ref()?;
            if !is_const_or_unmodified_var(symbol_id, decl_id, ctx) {
                return None;
            }
            visited.push(symbol_id);
            let len = get_static_string_utf16_len_inner(init, ctx, visited);
            visited.pop();
            len
        }
        _ => None,
    }
}

struct PreferStringStartsEndsWithSideEffectsContext<'c, 'a> {
    ctx: &'c LintContext<'a>,
}

impl<'a> GlobalContext<'a> for PreferStringStartsEndsWithSideEffectsContext<'_, 'a> {
    fn is_global_reference(&self, reference: &oxc_ast::ast::IdentifierReference<'a>) -> bool {
        reference.is_global_reference(self.ctx.scoping())
    }
}

impl<'a> MayHaveSideEffectsContext<'a> for PreferStringStartsEndsWithSideEffectsContext<'_, 'a> {
    fn annotations(&self) -> bool {
        false
    }

    fn manual_pure_functions(&self, _callee: &Expression) -> bool {
        false
    }

    fn property_read_side_effects(&self) -> PropertyReadSideEffects {
        PropertyReadSideEffects::All
    }

    fn unknown_global_side_effects(&self) -> bool {
        true
    }
}

fn do_fix<'a>(
    fixer: RuleFixer<'_, 'a>,
    err_kind: ErrorKind,
    call_expr: &CallExpression<'a>,
) -> RuleFix {
    let Some(target_span) = can_replace(call_expr) else { return fixer.noop() };
    let (argument, method) = match err_kind {
        ErrorKind::StartsWith(arg) => {
            (arg.into_iter().map(std::char::from_u32).collect::<Option<String>>(), "startsWith")
        }
        ErrorKind::EndsWith(arg) => {
            (arg.into_iter().map(std::char::from_u32).collect::<Option<String>>(), "endsWith")
        }
    };
    let Some(argument) = argument else { return fixer.noop() };
    let mut content = fixer.codegen();
    content.print_str(&format!(r"{}.{}(", fixer.source_range(target_span), method));
    content.print_string(&argument);
    content.print_str(r")");
    fixer.replace(call_expr.span, content.into_source_text())
}

fn can_replace(call_expr: &CallExpression) -> Option<Span> {
    if call_expr.arguments.len() != 1 {
        return None;
    }

    let arg = &call_expr.arguments[0];
    let expr = arg.as_expression()?;
    match expr.without_parentheses() {
        Expression::StringLiteral(s) => Some(s.span),
        Expression::TemplateLiteral(s) => Some(s.span),
        Expression::Identifier(ident) => Some(ident.span),
        Expression::StaticMemberExpression(m) => Some(m.span),
        Expression::ComputedMemberExpression(m) => Some(m.span),
        Expression::CallExpression(c) => Some(c.span),
        _ => None,
    }
}

enum ErrorKind {
    StartsWith(Vec<u32>),
    EndsWith(Vec<u32>),
}

fn check_regex(regexp_lit: &RegExpLiteral) -> Option<ErrorKind> {
    let pattern_text = regexp_lit.regex.pattern.text.as_str();
    if regexp_lit.regex.flags.intersects(RegExpFlags::M)
        || (regexp_lit.regex.flags.intersects(RegExpFlags::I | RegExpFlags::M)
            && is_useless_case_sensitive_regex_flag(pattern_text))
    {
        return None;
    }

    let alternatives =
        regexp_lit.regex.pattern.pattern.as_ref().map(|pattern| &pattern.body.body)?;
    // Must not be something with multiple alternatives like `/^a|b/`
    if alternatives.len() > 1 {
        return None;
    }
    let pattern_terms = alternatives.first().map(|it| &it.body)?;

    if let Some(Term::BoundaryAssertion(boundary_assert)) = pattern_terms.first()
        && boundary_assert.kind == BoundaryAssertionKind::Start
    {
        return pattern_terms
            .iter()
            .skip(1)
            .map(|t| if let Term::Character(c) = t { Some(c.value) } else { None })
            .collect::<Option<Vec<_>>>()
            .map(ErrorKind::StartsWith);
    }

    // A fresh sticky regex only matches at index zero, unlike `endsWith()`.
    if regexp_lit.regex.flags.intersects(RegExpFlags::Y) {
        return None;
    }

    if let Some(Term::BoundaryAssertion(boundary_assert)) = pattern_terms.last()
        && boundary_assert.kind == BoundaryAssertionKind::End
    {
        return pattern_terms
            .iter()
            .take(pattern_terms.len() - 1)
            .map(|t| if let Term::Character(c) = t { Some(c.value) } else { None })
            .collect::<Option<Vec<_>>>()
            .map(ErrorKind::EndsWith);
    }

    None
}

// `/^#/i` => `true` (the `i` flag is useless)
// `/^foo/i` => `false` (the `i` flag is not useless)
fn is_useless_case_sensitive_regex_flag(pattern_text: &str) -> bool {
    // ignore `^` and `$` (start and end of string)
    let pat = pattern_text.trim_start_matches('^').trim_end_matches('$');
    pat.chars().any(|c| c.is_ascii_alphabetic())
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        // Unicorn Tests
        r#"foo.startsWith("bar")"#,
        r#"foo.endsWith("bar")"#,
        r#"reject(new Error("foo"))"#,
        r#""".test()"#,
        r"test()",
        r"test.test()",
        r#"startWith("bar")"#,
        r"foo()()",
        r"if (foo.match(/^foo/)) {}",
        r"obj.test(/^foo/)",
        r"fn(/^foo/.test)",
        r"new (/^foo/.test)(bar)",
        r"/^foo/.test?.(bar)",
        r"(/^foo/ as RegExp).test(bar)",
        r"if (/^foo/.exec(foo)) {}",
        r"/foo/.test(bar)",
        r"/^foo$/.test(bar)",
        r"/^foo+/.test(bar)",
        r"/foo+$/.test(bar)",
        r"/^[,af]/.test(bar)",
        r"/[,af]$/.test(bar)",
        r"/^\w/.test(bar)",
        r"/\w$/.test(bar)",
        r"/^foo./.test(bar)",
        r"/foo.$/.test(bar)",
        r"/\^foo/.test(bar)",
        r"/^foo/i.test(bar)",
        r"/^foo0/i.test(bar)",
        r"/^foo/m.test(bar)",
        r"/^foo/im.test(bar)",
        r"/^A|B/.test(bar)",
        r"/A|B$/.test(bar)",
        r"/foo$/y.test(bar)",
        // Additional tests
        r"/^http/i.test(uri)",
        r"if (/^a/i.test(hex)) {}",
        r"if (/a$/i.test(hex)) {}",
        // indexOf — valid
        r#"value.indexOf("f") === 0"#,
        r#"const arr = ["f"]; arr.indexOf("f") === 0"#,
        r#""foo".indexOf("f") === 1"#,
        r#""foo".indexOf("f", 1) === 0"#,
        r#""foo".indexOf?.("f") === 0"#,
        r#""foo"?.indexOf("f") === 0"#,
        r#""foo"["indexOf"]("f") === 0"#,
        r#""foo".indexOf(...["f"]) === 0"#,
        r#"let s = "foo"; s = bar(); s.indexOf("f") === 0"#,
        r#"const value: unknown = "text"; value.indexOf("t") === 0"#,
        r#"const value: string | undefined = "text"; value.indexOf("t") === 0"#,
        // slice — valid
        r#"value.slice(0, 5) === "shark""#,
        r#"const value = [1, 2, 3]; value.slice(0, 1) === "1""#,
        r#""shark".slice?.(0, 5) === "shark""#,
        r#""shark"?.slice(0, 5) === "shark""#,
        r#""shark"["slice"](0, 5) === "shark""#,
        r#""shark".slice(...[0, 5]) === "shark""#,
        r#""shark".slice(0, ...[5]) === "shark""#,
        r#""shark".slice(1, 5) === "shark""#,
        r#""shark".slice(0, 4) === "shark""#,
        r#""shark".slice(-4) === "shark""#,
        r#""shark".slice(-5, -1) === "shark""#,
        r"function foo(value: string, prefix: string, other: string) { return value.slice(0, other.length) === prefix; }",
        r#""shark".slice(-0) === """#,
        r#"const suffix = ""; "shark".slice(-suffix.length) === suffix"#,
        r"function foo(value: string, suffix: string) { return value.slice(-suffix.length) === suffix; }",
        r#""shark".slice(0, 5) === 123"#,
        r#""shark".slice(-5) === /shark/"#,
        r#""shark".slice(0, 5) === prefix"#,
        r"const modes = new Set(['foo']); modes.clear(); 'foo'.slice(0, 1) === (modes.size ? 'f' : 'foo');",
        r"const modes = new Set(['foo']); modes.clear(); 'foo'.slice(0, 1) === ((modes.size && 'f') || prefix);",
        r#"var foo = "hello"; var foo = ["h"]; foo.indexOf("h") === 0;"#,
        r#"var s = "hello"; var s = ["h"]; s.slice(0, 1) === "h";"#,
        r#"if (cond) { var s = "abc"; } s.indexOf("a") === 0;"#,
        r#"s.indexOf("a") === 0; var s = "abc";"#,
    ];

    let fail = vec![
        r"/^foo/.test(bar)",
        r"/foo$/.test(bar)",
        r"/\$$/.test(bar)",
        r"/^\^/.test(bar)",
        r"/^!/.test(bar)",
        r"/!$/.test(bar)",
        r"/^ /.test(bar)",
        r"/ $/.test(bar)",
        r"const foo = {}; /^abc/.test(foo);",
        r"const foo = 123; /^abc/.test(foo);",
        r#"const foo = "hello"; /^abc/.test(foo);"#,
        r"/^b/.test((a))",
        r"(/^b/).test((a))",
        r"const fn = async () => /^b/.test(await foo)",
        r"const fn = async () => (/^b/).test(await foo)",
        r#"/^a/.test("string")"#,
        r#"/^a/.test((0, "string"))"#,
        r"async function a() {return /^a/.test(await foo())}",
        r"/^a/.test(foo + bar)",
        r"/^a/.test(foo || bar)",
        r"/^a/.test(new SomeString)",
        r"/^a/.test(new (SomeString))",
        r"/^a/.test(new SomeString())",
        r"/^a/.test(new new SomeClassReturnsAStringSubClass())",
        r"/^a/.test(new SomeString(/* comment */))",
        r#"/^a/.test(new SomeString("string"))"#,
        r"/^a/.test(foo.bar)",
        r"/^a/.test(foo.bar())",
        r"/^a/.test(foo?.bar)",
        r"/^a/.test(foo?.bar())",
        r"/^a/.test(`string`)",
        r"/^a/.test(tagged`string`)",
        r#"(/^a/).test((0, "string"))"#,
        r"/^a/.test(true ? a : b)",
        r"/a$/.test(a ??= b)",
        r"/^a/.test(a || b)",
        r"/^a/.test(a && b)",
        r#"/^a/u.test("string")"#,
        r#"/^a/v.test("string")"#,
        r"/a$/.test(`${unknown}`)",
        r"/a$/.test(String(unknown))",
        r"const a = /你$/.test('a');",
        r"const a = /^你/.test('a');",
        r"if (/^#/i.test(hex)) {}",
        r"if (/#$/i.test(hex)) {}",
        // indexOf — invalid
        r#""foo".indexOf("f") === 0"#,
        r#"`foo`.indexOf("f") === 0"#,
        r#"String(x).indexOf("f") === 0"#,
        r#""foo".indexOf("f") !== 0"#,
        r#""foo".indexOf("f") /* comment */ === 0"#,
        r"function foo(s: string) { return s.indexOf(bar!) === 0; }",
        r#"0 === "foo".indexOf("f")"#,
        r#"0 !== "foo".indexOf("f")"#,
        r#""foo".indexOf("f") == 0"#,
        r#""foo".indexOf("f") != 0"#,
        r#"const foo = "hello"; foo.indexOf("h") === 0"#,
        r#"(typeof foo).indexOf("u") === 0"#,
        r#"("a" + b).indexOf("a") === 0"#,
        r#"function foo(bar: string) { return bar.indexOf("x") === 0; }"#,
        r#"type StringAlias = string; function foo(bar: StringAlias) { return bar.indexOf("x") === 0; }"#,
        r#"(foo as string).indexOf("x") === 0"#,
        r#"(foo satisfies string).indexOf("x") === 0"#,
        r#"function foo(bar: string) { return bar!.indexOf("x") === 0; }"#,
        r#"(a ? "foo" : "bar").indexOf("f") === 0"#,
        r#"(0, "foo").indexOf("f") === 0"#,
        r#""foo".indexOf((0, "f")) === 0"#,
        r#"String.fromCharCode(65).indexOf("A") === 0"#,
        r#"String.fromCodePoint(65).indexOf("A") === 0"#,
        r#"("foo").indexOf("f") === 0"#,
        r#"let foo = "hello"; foo.indexOf("h") === 0"#,
        r#""foo".indexOf(/f/) === 0"#,
        r#"const pattern = /f/; "foo".indexOf(pattern) === 0"#,
        r#""foo".indexOf(new RegExp("f")) === 0"#,
        r#""foo".indexOf(bar) === 0"#,
        "foo\n0 === (value as string).indexOf(\"x\")",
        "foo\n0 === (\"a\" + value).indexOf(\"a\")",
        // slice — invalid
        r"'barbaz'.slice(0, 3) === 'bar'",
        r"'foobaz'.slice(-3) === 'baz'",
        r#""shark".slice(0, 5) === "shark""#,
        r#""shark".slice(-5) === "shark""#,
        r#""shark" === "shark".slice(0, 5)"#,
        r#""shark" !== "shark".slice(-5)"#,
        r#""shark".slice(0, 5) == "shark""#,
        r#""shark".slice(0, 5) !== "shark""#,
        r#""shark".slice(-5) != "shark""#,
        r#"("shark").slice(0, 5) === "shark""#,
        r"function foo(value: string, prefix: string) { return value.slice(0, prefix.length) === prefix; }",
        r#"("a" + value).slice(0, 1) === "a""#,
        r#"function foo(value: string) { return value!.slice(0, 1) === "x"; }"#,
        "const value: string = \"x\"\nvalue!.slice(0, 1) === \"x\"",
        r#""shark".slice(0, 1) === (0, "s")"#,
        r#""shark".slice(-1) === (0, "k")"#,
        r#"const suffix = "ark"; "shark".slice(-suffix.length) === suffix"#,
        r#""shark".slice(0, 5) /* comment */ === "shark""#,
        "foo\n\"x\" === (value as string).slice(0, 1)",
        "foo\n\"a\" !== (\"a\" + value).slice(-1)",
        r#""x" === String(getVal()).slice(0, 1)"#,
        r#"({value: "abc"}.value.indexOf("a")) === 0;"#,
        r#"({value: "abc"}.value.slice(0, 1)) === "a";"#,
        r#"const value = ({value: "abc"}.value.indexOf("a")) === 0;"#,
        r#"({value: "abc"}.value.indexOf("a")) !== 0;"#,
    ];

    let fix = vec![
        ("/^foo/.test(x)", r"x.startsWith('foo')"),
        ("((/^foo/)).test(x)", r"x.startsWith('foo')"),
        ("(/^foo/.test)(x)", r"x.startsWith('foo')"),
        ("(/^foo/?.test)(x)", r"x.startsWith('foo')"),
        ("(/^foo/.test as Function)(x)", r"x.startsWith('foo')"),
        ("/foo$/.test(x)", r"x.endsWith('foo')"),
        ("/^foo/.test(x.y)", r"x.y.startsWith('foo')"),
        ("/foo$/.test(x.y)", r"x.y.endsWith('foo')"),
        ("/^foo/.test('x')", r"'x'.startsWith('foo')"),
        ("/foo$/.test('x')", r"'x'.endsWith('foo')"),
        ("/^foo/.test(`x${y}`)", r"`x${y}`.startsWith('foo')"),
        ("/foo$/.test(`x${y}`)", r"`x${y}`.endsWith('foo')"),
        ("/^foo/.test(String(x))", r"String(x).startsWith('foo')"),
        ("/foo$/.test(String(x))", r"String(x).endsWith('foo')"),
        // https://github.com/oxc-project/oxc/issues/10523
        (
            r"const makePosix = str => /^\\\\\?\\/.test(str)",
            r"const makePosix = str => str.startsWith('\\\\?\\')",
        ),
        ("/^'/.test('foo')", r"'foo'.startsWith('\'')"),
        (r#"/^"/.test('foo')"#, r#"'foo'.startsWith('"')"#),
        // should not get fixed
        ("/^foo/.test(new String('bar'))", "/^foo/.test(new String('bar'))"),
        ("/^foo/.test(x as string)", "/^foo/.test(x as string)"),
        ("/^foo/.test(5)", "/^foo/.test(5)"),
        ("/^foo/.test(x?.y)", "/^foo/.test(x?.y)"),
        ("/^foo/.test(x + y)", "/^foo/.test(x + y)"),
        // indexOf fixes
        (r#""foo".indexOf("f") === 0"#, r#""foo".startsWith("f")"#),
        (r#"`foo`.indexOf("f") === 0"#, r#"`foo`.startsWith("f")"#),
        (r#"String(x).indexOf("f") === 0"#, r#"String(x).startsWith("f")"#),
        (r#""foo".indexOf("f") !== 0"#, r#"!"foo".startsWith("f")"#),
        (r#"0 === "foo".indexOf("f")"#, r#""foo".startsWith("f")"#),
        (r#"0 !== "foo".indexOf("f")"#, r#"!"foo".startsWith("f")"#),
        (r#""foo".indexOf("f") == 0"#, r#""foo".startsWith("f")"#),
        (r#""foo".indexOf("f") != 0"#, r#"!"foo".startsWith("f")"#),
        (
            r#"const foo = "hello"; foo.indexOf("h") === 0"#,
            r#"const foo = "hello"; foo.startsWith("h")"#,
        ),
        (r#"(typeof foo).indexOf("u") === 0"#, r#"(typeof foo).startsWith("u")"#),
        (r#"("a" + b).indexOf("a") === 0"#, r#"("a" + b).startsWith("a")"#),
        (
            r#"function foo(bar: string) { return bar.indexOf("x") === 0; }"#,
            r#"function foo(bar: string) { return bar.startsWith("x"); }"#,
        ),
        (
            r#"type StringAlias = string; function foo(bar: StringAlias) { return bar.indexOf("x") === 0; }"#,
            r#"type StringAlias = string; function foo(bar: StringAlias) { return bar.startsWith("x"); }"#,
        ),
        (r#"(foo as string).indexOf("x") === 0"#, r#"(foo as string).startsWith("x")"#),
        (
            r#"(foo satisfies string).indexOf("x") === 0"#,
            r#"(foo satisfies string).startsWith("x")"#,
        ),
        (
            r#"function foo(bar: string) { return bar!.indexOf("x") === 0; }"#,
            r#"function foo(bar: string) { return bar!.startsWith("x"); }"#,
        ),
        (r#"(a ? "foo" : "bar").indexOf("f") === 0"#, r#"(a ? "foo" : "bar").startsWith("f")"#),
        (r#"(0, "foo").indexOf("f") === 0"#, r#"(0, "foo").startsWith("f")"#),
        (r#""foo".indexOf((0, "f")) === 0"#, r#""foo".startsWith((0, "f"))"#),
        (
            r#"String.fromCharCode(65).indexOf("A") === 0"#,
            r#"String.fromCharCode(65).startsWith("A")"#,
        ),
        (
            r#"String.fromCodePoint(65).indexOf("A") === 0"#,
            r#"String.fromCodePoint(65).startsWith("A")"#,
        ),
        (r#"("foo").indexOf("f") === 0"#, r#"("foo").startsWith("f")"#),
        (
            r#"let foo = "hello"; foo.indexOf("h") === 0"#,
            r#"let foo = "hello"; foo.startsWith("h")"#,
        ),
        (
            "foo\n0 === (value as string).indexOf(\"x\")",
            "foo\n;(value as string).startsWith(\"x\")",
        ),
        ("foo\n0 === (\"a\" + value).indexOf(\"a\")", "foo\n;(\"a\" + value).startsWith(\"a\")"),
        // indexOf — should not autofix (comment or non-string arg)
        (r#""foo".indexOf("f") /* comment */ === 0"#, r#""foo".indexOf("f") /* comment */ === 0"#),
        (
            r"function foo(s: string) { return s.indexOf(bar!) === 0; }",
            r"function foo(s: string) { return s.indexOf(bar!) === 0; }",
        ),
        (r#""foo".indexOf(/f/) === 0"#, r#""foo".indexOf(/f/) === 0"#),
        (r#""foo".indexOf(bar) === 0"#, r#""foo".indexOf(bar) === 0"#),
        // slice fixes
        (r"'barbaz'.slice(0, 3) === 'bar'", r"'barbaz'.startsWith('bar')"),
        (r"'foobaz'.slice(-3) === 'baz'", r"'foobaz'.endsWith('baz')"),
        (r#""shark".slice(0, 5) === "shark""#, r#""shark".startsWith("shark")"#),
        (r#""shark".slice(-5) === "shark""#, r#""shark".endsWith("shark")"#),
        (r#""shark" === "shark".slice(0, 5)"#, r#""shark".startsWith("shark")"#),
        (r#""shark" !== "shark".slice(-5)"#, r#"!"shark".endsWith("shark")"#),
        (r#""shark".slice(0, 5) == "shark""#, r#""shark".startsWith("shark")"#),
        (r#""shark".slice(0, 5) !== "shark""#, r#"!"shark".startsWith("shark")"#),
        (r#""shark".slice(-5) != "shark""#, r#"!"shark".endsWith("shark")"#),
        (r#"("shark").slice(0, 5) === "shark""#, r#"("shark").startsWith("shark")"#),
        (
            r"function foo(value: string, prefix: string) { return value.slice(0, prefix.length) === prefix; }",
            r"function foo(value: string, prefix: string) { return value.startsWith(prefix); }",
        ),
        (r#"("a" + value).slice(0, 1) === "a""#, r#"("a" + value).startsWith("a")"#),
        (
            r#"function foo(value: string) { return value!.slice(0, 1) === "x"; }"#,
            r#"function foo(value: string) { return value!.startsWith("x"); }"#,
        ),
        (
            "const value: string = \"x\"\nvalue!.slice(0, 1) === \"x\"",
            "const value: string = \"x\"\nvalue!.startsWith(\"x\")",
        ),
        (r#""shark".slice(0, 1) === (0, "s")"#, r#""shark".startsWith((0, "s"))"#),
        (r#""shark".slice(-1) === (0, "k")"#, r#""shark".endsWith((0, "k"))"#),
        (
            r#"const suffix = "ark"; "shark".slice(-suffix.length) === suffix"#,
            r#"const suffix = "ark"; "shark".endsWith(suffix)"#,
        ),
        (
            r#""shark".slice(0, 5) /* comment */ === "shark""#,
            r#""shark".slice(0, 5) /* comment */ === "shark""#,
        ),
        (
            "foo\n\"x\" === (value as string).slice(0, 1)",
            "foo\n;(value as string).startsWith(\"x\")",
        ),
        ("foo\n\"a\" !== (\"a\" + value).slice(-1)", "foo\n!(\"a\" + value).endsWith(\"a\")"),
        (r#""x" === String(getVal()).slice(0, 1)"#, r#"String(getVal()).startsWith("x")"#),
        (
            r#"({value: "abc"}.value.indexOf("a")) === 0;"#,
            r#"({value: "abc"}.value).startsWith("a");"#,
        ),
        (
            r#"({value: "abc"}.value.slice(0, 1)) === "a";"#,
            r#"({value: "abc"}.value).startsWith("a");"#,
        ),
        (
            r#"const value = ({value: "abc"}.value.indexOf("a")) === 0;"#,
            r#"const value = {value: "abc"}.value.startsWith("a");"#,
        ),
        (
            r#"({value: "abc"}.value.indexOf("a")) !== 0;"#,
            r#"!{value: "abc"}.value.startsWith("a");"#,
        ),
    ];

    Tester::new(PreferStringStartsEndsWith::NAME, PreferStringStartsEndsWith::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();

    let ts_fail = vec![r#"(<string>foo).indexOf("x") === 0"#];
    let ts_fix = vec![(r#"(<string>foo).indexOf("x") === 0"#, r#"(<string>foo).startsWith("x")"#)];
    Tester::new(
        PreferStringStartsEndsWith::NAME,
        PreferStringStartsEndsWith::PLUGIN,
        vec![],
        ts_fail,
    )
    .change_rule_path_extension("ts")
    .expect_fix(ts_fix)
    .test();

    // Verify concise arrow body wraps ambiguous leading `{...}` in parens and side-effecting
    // slice comparisons are emitted only as Suggestion (not Fix).
    let extra_pass = vec![
        r#"let target: string = "abc"; (target = "xyz", "abc") === target.slice(0, 3);"#,
        r#"function h(value: string, obj: { prefix: string }) { return value.slice(0, (obj.prefix as string).length) === (obj.prefix as string); }"#,
    ];
    let extra_fail = vec![
        r#"const f = () => ({value: "abc"}.value.indexOf("a")) === 0;"#,
        r#"const f = () => ({value: "abc"}.value.slice(0, 1)) === "a";"#,
        r#"export default ({value: "abc"}.value.indexOf("a")) === 0;"#,
        r#""x" === String(getVal()).slice(0, 1)"#,
    ];
    let extra_fix = vec![
        (
            r#"const f = () => ({value: "abc"}.value.indexOf("a")) === 0;"#,
            r#"const f = () => ({value: "abc"}.value).startsWith("a");"#,
            None,
            FixKind::Fix,
        ),
        (
            r#"const f = () => ({value: "abc"}.value.slice(0, 1)) === "a";"#,
            r#"const f = () => ({value: "abc"}.value).startsWith("a");"#,
            None,
            FixKind::Fix,
        ),
        (
            r#"export default ({value: "abc"}.value.indexOf("a")) === 0;"#,
            r#"export default ({value: "abc"}.value).startsWith("a");"#,
            None,
            FixKind::Fix,
        ),
        (
            r#""x" === String(getVal()).slice(0, 1)"#,
            r#""x" === String(getVal()).slice(0, 1)"#,
            None,
            FixKind::Fix,
        ),
        (
            r#""x" === String(getVal()).slice(0, 1)"#,
            r#"String(getVal()).startsWith("x")"#,
            None,
            FixKind::Suggestion,
        ),
    ];
    Tester::new(
        PreferStringStartsEndsWith::NAME,
        PreferStringStartsEndsWith::PLUGIN,
        extra_pass,
        extra_fail,
    )
    .change_rule_path_extension("ts")
    .expect_fix(extra_fix)
    .test();
}
