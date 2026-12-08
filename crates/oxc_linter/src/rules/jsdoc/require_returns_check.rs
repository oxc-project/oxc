use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{
        Argument, ArrayExpressionElement, ArrayPatternElement, ArrowFunctionBody,
        ArrowFunctionExpression, BindingPattern, BlockStatement, CallExpression, ChainElement,
        ClassElement, Expression, FormalParameters, Function, FunctionBody, FunctionType,
        MethodDefinitionKind, NewExpression, ObjectPropertyKind, PropertyKey, Statement, TSType,
        TSTypeAnnotation, TSTypeName, VariableDeclarator,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::{JSDoc, JSDocTag};
use oxc_span::Span;

use crate::{
    AstNode,
    config::{JSDocMode, JSDocPluginSettings},
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{get_function_nearest_jsdoc_node, should_ignore_as_internal, should_ignore_as_private},
};

// Native types that an async function should not document with `@returns`
// <https://github.com/gajus/eslint-plugin-jsdoc/blob/v65.0.1/src/jsdocUtils.js#L1984>
const STRICT_NATIVE_TYPES: [&str; 12] = [
    "undefined",
    "null",
    "boolean",
    "number",
    "bigint",
    "string",
    "symbol",
    "object",
    "Array",
    "Function",
    "Date",
    "RegExp",
];

// Tags that void a `@returns` check: an abstract/incomplete function may
// document a return value provided by a subclass.
// <https://github.com/gajus/eslint-plugin-jsdoc/blob/v65.0.1/src/rules/requireReturnsCheck.js#L35>
const VOIDING_TAG_NAMES: [&str; 5] = ["abstract", "virtual", "class", "constructor", "interface"];

// In `closure` mode, a structural interface (`@record`) voids the check too
const CLOSURE_VOIDING_TAG_NAMES: [&str; 6] =
    ["abstract", "virtual", "class", "constructor", "interface", "record"];

// Tags which (like `@typedef`) define a name for a type in the document,
// used to resolve names referenced by `@returns {SomeName}`.
// <https://github.com/gajus/eslint-plugin-jsdoc/blob/v65.0.1/src/jsdocUtils.js#L1177>
const NAMEPATH_DEFINING_TAG_NAMES: [&str; 21] = [
    "alias",
    "callback",
    "class",
    "const",
    "constant",
    "constructor",
    "constructs",
    "event",
    "exports",
    "external",
    "func",
    "function",
    "host",
    "interface",
    "member",
    "method",
    "mixin",
    "module",
    "name",
    "namespace",
    "typedef",
];

fn missing_return_diagnostic(span: Span, tag_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "JSDoc @{tag_name} declaration present but return expression not available in function."
    ))
    .with_label(span)
}

fn unexpected_never_diagnostic(span: Span, tag_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "JSDoc @{tag_name} declaration set with \"never\" but return expression is present in function."
    ))
    .with_label(span)
}

fn duplicate_returns_diagnostic(span: Span, tag_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Found more than one @{tag_name} declaration.")).with_label(span)
}

fn native_type_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(
        "Function is async or otherwise returns a Promise but the return type is a native type.",
    )
    .with_label(span)
}

fn unexpected_tag_diagnostic(span: Span, message: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(message.to_string()).with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct RequireReturnsCheck(Box<RequireReturnsCheckConfig>);

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct RequireReturnsCheckConfig {
    /// Do not report async functions, and treat any returned `Promise` as a
    /// return value.
    exempt_async: bool,
    /// Do not report generator functions. Defaults to `true` in the default
    /// `typescript` mode (and to `false` otherwise).
    exempt_generators: Option<bool>,
    /// Report async functions documented with a native return type.
    no_native_types: bool,
    /// Report a missing return even when the documented type can be
    /// `undefined` or `void`.
    report_missing_return_for_undefined_types: bool,
}

impl Default for RequireReturnsCheckConfig {
    fn default() -> Self {
        Self {
            exempt_async: true,
            exempt_generators: None,
            no_native_types: true,
            report_missing_return_for_undefined_types: false,
        }
    }
}

// See <https://github.com/oxc-project/oxc/issues/6050> for documentation details.
declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires a return statement in the function body if a `@returns` tag
    /// is specified in the JSDoc comment, and reports if multiple `@returns`
    /// tags are present.
    ///
    /// ### Why is this bad?
    ///
    /// A documented return value that the function does not actually produce
    /// makes the documentation misleading.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /**
    ///  * @returns {string} Foo.
    ///  */
    /// function quux() {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /**
    ///  * @returns {string} Foo.
    ///  */
    /// function quux() {
    ///     return 'foo';
    /// }
    /// ```
    RequireReturnsCheck,
    jsdoc,
    pedantic,
    recommended,
    pending,
    config = RequireReturnsCheckConfig,
    version = "next",
    short_description = "Requires that a function with a `@returns` tag returns a value.",
);

impl Rule for RequireReturnsCheck {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let func = match node.kind() {
            AstKind::Function(func) => FuncLike::Function(func),
            AstKind::ArrowFunctionExpression(arrow) => FuncLike::Arrow(arrow),
            _ => return,
        };

        // If no JSDoc is found, skip
        let Some(func_def_node) = get_function_nearest_jsdoc_node(node, ctx) else {
            return;
        };
        let Some(jsdoc) = ctx.jsdoc().get_one_by_node(ctx.nodes(), func_def_node) else {
            return;
        };

        let settings = &ctx.settings().jsdoc;
        let mode = settings.mode;
        let config = &self.0;

        if should_ignore_as_internal(jsdoc, settings) || should_ignore_as_private(jsdoc, settings) {
            return;
        }

        // Blocks with these tags document functions that are incomplete by
        // design, so a missing return is not reported
        let voiding_tag_names = match mode {
            JSDocMode::Closure | JSDocMode::Permissive => CLOSURE_VOIDING_TAG_NAMES.as_slice(),
            JSDocMode::TypeScript | JSDocMode::Jsdoc => VOIDING_TAG_NAMES.as_slice(),
        };
        if jsdoc.tags().iter().any(|tag| {
            voiding_tag_names.iter().any(|name| tag.kind.parsed().eq_ignore_ascii_case(name))
        }) {
            return;
        }

        // Class constructors return `this` implicitly
        if is_constructor_function(node, ctx) {
            return;
        }

        // Methods of a class documented as an interface are not implemented here
        if class_has_tag(node, ctx, "interface")
            || mode == JSDocMode::Closure && class_has_tag(node, ctx, "record")
        {
            return;
        }

        let is_async = func.is_async();
        if config.exempt_async && is_async {
            return;
        }

        // `tagNamePreference` may block the `returns` tag entirely
        if let Some(message) = settings.blocked_tag_message("returns") {
            if let Some(tag) =
                jsdoc.tags().iter().find(|tag| tag.kind.parsed().eq_ignore_ascii_case("returns"))
            {
                ctx.diagnostic(unexpected_tag_diagnostic(tag.kind.span, &message));
            }
            return;
        }

        let tag_name = preferred_returns_tag_name(settings);

        // The aliases of the preferred tag are also accepted,
        // e.g. `@return` for `@returns`
        let tags: Vec<&JSDocTag> = jsdoc
            .tags()
            .iter()
            .filter(|tag| canonical_tag_name(tag.kind.parsed(), settings) == tag_name)
            .collect();

        let Some(tag) = tags.first() else { return };
        if tags.len() > 1 {
            ctx.diagnostic(duplicate_returns_diagnostic(jsdoc.comment_span(), &tag_name));
            return;
        }

        let (type_part, _) = tag.type_comment();
        let type_str = type_part.as_ref().map_or("", |t| t.parsed());

        // An assertion function (`asserts x is T`) returns nothing
        // <https://www.typescriptlang.org/docs/handbook/release-notes/typescript-3-7.html#assertion-functions>
        if has_asserts_keyword(type_str) {
            return;
        }

        let return_never = type_str == "never";
        let report_span = jsdoc.comment_span();

        if return_never && func.has_value_or_executor_has_non_empty_resolve_value(false, false) {
            ctx.diagnostic(unexpected_never_diagnostic(report_span, &tag_name));
            return;
        }

        if config.no_native_types && is_async && STRICT_NATIVE_TYPES.contains(&type_str) {
            ctx.diagnostic(native_type_diagnostic(report_span));
            return;
        }

        let exempt_generators = config.exempt_generators.unwrap_or(mode == JSDocMode::TypeScript);

        // In case a return value is declared in JSDoc, we also expect one in the code
        if !return_never
            && (config.report_missing_return_for_undefined_types
                || !may_return_undefined(type_str, ctx))
            && ((type_str.is_empty()
                && !func
                    .has_value_or_executor_has_non_empty_resolve_value(config.exempt_async, false))
                || (!type_str.is_empty()
                    && !func.has_value_or_executor_has_non_empty_resolve_value(
                        config.exempt_async,
                        true,
                    )))
            && (!exempt_generators || !func.is_generator())
        {
            ctx.diagnostic(missing_return_diagnostic(report_span, &tag_name));
        }
    }
}

/// A function or arrow function with a JSDoc block
#[derive(Clone, Copy)]
enum FuncLike<'a> {
    Function(&'a Function<'a>),
    Arrow(&'a ArrowFunctionExpression<'a>),
}

impl FuncLike<'_> {
    fn is_async(&self) -> bool {
        match self {
            FuncLike::Function(func) => func.r#async,
            FuncLike::Arrow(arrow) => arrow.r#async,
        }
    }

    fn is_generator(&self) -> bool {
        match self {
            FuncLike::Function(func) => func.generator,
            FuncLike::Arrow(_) => false,
        }
    }

    /// Whether the function has a `return` statement with a value (a `Promise`
    /// executor resolving with a value counts), or declares one with a return
    /// type annotation.
    ///
    /// With `all_branches`, every branch must return a value.
    ///
    /// Port of `hasValueOrExecutorHasNonEmptyResolveValue`
    /// <https://github.com/gajus/eslint-plugin-jsdoc/blob/main/src/utils/hasReturnValue.js>
    fn has_value_or_executor_has_non_empty_resolve_value(
        &self,
        any_prom: bool,
        all_branches: bool,
    ) -> bool {
        if all_branches {
            // A bare `return;` on any explored branch cancels the check
            has_return_value(self, any_prom, true).unwrap_or(false)
                && all_branches_have_return_values(self, any_prom)
        } else {
            has_return_value(self, any_prom, false).unwrap_or(false)
        }
    }
}

/// Returns `None` on a bare `return;` when `throw_null` is `true`,
/// mirroring the exception thrown by eslint-plugin-jsdoc's `hasReturnValue`
fn has_return_value(func: &FuncLike<'_>, any_prom: bool, throw_null: bool) -> Option<bool> {
    match func {
        FuncLike::Function(func) => {
            if func.r#type == FunctionType::TSDeclareFunction {
                return Some(has_declared_return_value(func.return_type.as_deref(), any_prom));
            }
            match func.body.as_deref() {
                Some(body) => has_return_value_in_block(body, any_prom, throw_null),
                None => Some(false),
            }
        }
        FuncLike::Arrow(arrow) => {
            if let ArrowFunctionBody::FunctionBody(body) = &arrow.body {
                return has_return_value_in_block(body, any_prom, throw_null);
            }
            let Some(expr) = arrow.body.as_expression() else { return Some(false) };
            if let Some(new_expr) = new_promise_expression(unwrap_parens(expr)) {
                return Some(promise_filter(new_expr, any_prom));
            }
            Some(true)
        }
    }
}

fn all_branches_have_return_values(func: &FuncLike<'_>, any_prom: bool) -> bool {
    let body = match func {
        FuncLike::Function(func) => {
            if func.r#type == FunctionType::TSDeclareFunction {
                return has_declared_return_value(func.return_type.as_deref(), any_prom);
            }
            func.body.as_deref()
        }
        FuncLike::Arrow(arrow) => {
            let Some(expr) = arrow.body.as_expression() else {
                return match &arrow.body {
                    ArrowFunctionBody::FunctionBody(body) => body,
                    _ => unreachable!("`ArrowFunctionBody` is a function body or an expression"),
                }
                .statements
                .iter()
                .any(|stmt| matches!(stmt, Statement::ReturnStatement(_)));
            };
            return match new_promise_expression(unwrap_parens(expr)) {
                // An expression-bodied arrow counts as a single branch
                None => true,
                Some(new_expr) => promise_filter(new_expr, any_prom),
            };
        }
    };
    body.is_some_and(|body| {
        all_branches_in_stmts(&body.statements, any_prom)
            || body.statements.iter().any(|stmt| matches!(stmt, Statement::ReturnStatement(_)))
    })
}

fn has_return_value_in_block(
    body: &FunctionBody<'_>,
    any_prom: bool,
    throw_null: bool,
) -> Option<bool> {
    has_return_value_in_stmts(&body.statements, any_prom, throw_null)
}

fn has_return_value_in_stmts(
    stmts: &[Statement<'_>],
    any_prom: bool,
    throw_null: bool,
) -> Option<bool> {
    for stmt in stmts {
        // Returns of nested function declarations do not belong to this function
        if matches!(stmt, Statement::FunctionDeclaration(_)) {
            continue;
        }
        match has_return_value_in_stmt(stmt, any_prom, throw_null) {
            Some(true) => return Some(true),
            None => return None,
            Some(false) => {}
        }
    }
    Some(false)
}

fn has_return_value_in_stmt(
    stmt: &Statement<'_>,
    any_prom: bool,
    throw_null: bool,
) -> Option<bool> {
    match stmt {
        Statement::BlockStatement(block) => {
            has_return_value_in_stmts(&block.body, any_prom, throw_null)
        }
        Statement::DoWhileStatement(stmt) => {
            has_return_value_in_stmt(&stmt.body, any_prom, throw_null)
        }
        Statement::ForInStatement(stmt) => {
            has_return_value_in_stmt(&stmt.body, any_prom, throw_null)
        }
        Statement::ForOfStatement(stmt) => {
            has_return_value_in_stmt(&stmt.body, any_prom, throw_null)
        }
        Statement::ForStatement(stmt) => has_return_value_in_stmt(&stmt.body, any_prom, throw_null),
        Statement::LabeledStatement(stmt) => {
            has_return_value_in_stmt(&stmt.body, any_prom, throw_null)
        }
        Statement::WhileStatement(stmt) => {
            has_return_value_in_stmt(&stmt.body, any_prom, throw_null)
        }
        Statement::WithStatement(stmt) => {
            has_return_value_in_stmt(&stmt.body, any_prom, throw_null)
        }
        Statement::IfStatement(stmt) => {
            if has_return_value_in_stmt(&stmt.consequent, any_prom, throw_null)? {
                Some(true)
            } else {
                stmt.alternate
                    .as_ref()
                    .and_then(|alt| has_return_value_in_stmt(alt, any_prom, throw_null))
                    .or(Some(false))
            }
        }
        Statement::ReturnStatement(stmt) => {
            let Some(argument) = &stmt.argument else {
                return if throw_null { None } else { Some(false) };
            };
            if let Some(new_expr) = new_promise_expression(unwrap_parens(argument)) {
                return Some(promise_filter(new_expr, any_prom));
            }
            Some(true)
        }
        Statement::SwitchStatement(stmt) => {
            for case in &stmt.cases {
                for cons in &case.consequent {
                    if has_return_value_in_stmt(cons, any_prom, throw_null)? {
                        return Some(true);
                    }
                }
            }
            Some(false)
        }
        Statement::TryStatement(stmt) => {
            if has_return_value_in_stmts(&stmt.block.body, any_prom, throw_null)? {
                return Some(true);
            }
            if let Some(handler) = &stmt.handler
                && has_return_value_in_stmts(&handler.body.body, any_prom, throw_null)?
            {
                return Some(true);
            }
            match &stmt.finalizer {
                Some(finalizer) => has_return_value_in_stmts(&finalizer.body, any_prom, throw_null),
                None => Some(false),
            }
        }
        _ => Some(false),
    }
}

fn all_branches_in_block(block: &BlockStatement<'_>, any_prom: bool) -> bool {
    all_branches_in_stmts(&block.body, any_prom)
}

fn all_branches_in_stmts(stmts: &[Statement<'_>], any_prom: bool) -> bool {
    stmts.last().is_some_and(|stmt| all_branches_in_stmt(stmt, any_prom))
}

fn all_branches_in_stmt(stmt: &Statement<'_>, any_prom: bool) -> bool {
    match stmt {
        Statement::BlockStatement(block) => all_branches_in_block(block, any_prom),
        Statement::DoWhileStatement(stmt) => {
            if is_true_literal(&stmt.test) {
                // An infinite loop needs a single returning branch
                has_return_value_in_stmt(&stmt.body, any_prom, false).unwrap_or(false)
            } else {
                all_branches_in_stmt(&stmt.body, any_prom)
            }
        }
        Statement::WhileStatement(stmt) => {
            if is_true_literal(&stmt.test) {
                has_return_value_in_stmt(&stmt.body, any_prom, false).unwrap_or(false)
            } else {
                all_branches_in_stmt(&stmt.body, any_prom)
            }
        }
        Statement::ForStatement(stmt) => {
            if stmt.test.is_none() {
                has_return_value_in_stmt(&stmt.body, any_prom, false).unwrap_or(false)
            } else {
                all_branches_in_stmt(&stmt.body, any_prom)
            }
        }
        Statement::ForInStatement(stmt) => all_branches_in_stmt(&stmt.body, any_prom),
        Statement::ForOfStatement(stmt) => all_branches_in_stmt(&stmt.body, any_prom),
        Statement::LabeledStatement(stmt) => all_branches_in_stmt(&stmt.body, any_prom),
        Statement::WithStatement(stmt) => all_branches_in_stmt(&stmt.body, any_prom),
        Statement::IfStatement(stmt) => {
            all_branches_in_stmt(&stmt.consequent, any_prom)
                && stmt.alternate.as_ref().is_some_and(|alt| all_branches_in_stmt(alt, any_prom))
        }
        Statement::ReturnStatement(stmt) => {
            let Some(argument) = &stmt.argument else { return false };
            if let Some(new_expr) = new_promise_expression(unwrap_parens(argument)) {
                return promise_filter(new_expr, any_prom);
            }
            true
        }
        Statement::SwitchStatement(stmt) => {
            // A case may fall through to the next one, but the last case may
            // not fall off the end, and no case may `break` out
            let Some(last_case) = stmt.cases.last() else { return false };
            let Some(last_consequent) = last_case.consequent.last() else { return false };
            all_branches_in_stmt(last_consequent, any_prom)
                && stmt.cases.iter().all(|case| {
                    !case.consequent.iter().any(|cons| {
                        has_break(cons)
                            || matches!(
                                cons,
                                Statement::ReturnStatement(ret) if ret.argument.is_none()
                            )
                    })
                })
        }
        Statement::ThrowStatement(_) => true,
        Statement::TryStatement(stmt) => {
            // If `finally` returns, all branches return
            if let Some(finalizer) = &stmt.finalizer
                && all_branches_in_block(finalizer.as_ref(), any_prom)
            {
                return true;
            }
            if !all_branches_in_block(stmt.block.as_ref(), any_prom) {
                return false;
            }
            if let Some(handler) = &stmt.handler
                && !all_branches_in_block(handler.body.as_ref(), any_prom)
            {
                return false;
            }
            if let Some(finalizer) = &stmt.finalizer {
                // A bare `return;` in `finally` cancels the return
                if has_return_value_in_stmts(&finalizer.body, any_prom, true).is_none() {
                    return false;
                }
            }
            true
        }
        _ => false,
    }
}

/// Whether a statement in a `switch` case may `break` out of the `switch`
/// (a `break` in a nested loop, `switch` or function does not)
fn has_break(stmt: &Statement<'_>) -> bool {
    match stmt {
        Statement::BlockStatement(block) => block.body.iter().any(has_break),
        Statement::BreakStatement(_) => true,
        Statement::IfStatement(stmt) => {
            has_break(&stmt.consequent) || stmt.alternate.as_ref().is_some_and(has_break)
        }
        Statement::TryStatement(stmt) => {
            has_break_in_block(&stmt.block)
                || stmt.handler.as_deref().is_some_and(|handler| has_break_in_block(&handler.body))
                || stmt.finalizer.as_deref().is_some_and(has_break_in_block)
        }
        _ => false,
    }
}

fn has_break_in_block(block: &BlockStatement<'_>) -> bool {
    block.body.iter().any(has_break)
}

fn is_true_literal(expr: &Expression<'_>) -> bool {
    matches!(unwrap_parens(expr), Expression::BooleanLiteral(literal) if literal.value)
}

/// Whether the return type of a declared (body-less) function signature
/// declares a return value
fn has_declared_return_value(return_type: Option<&TSTypeAnnotation<'_>>, any_prom: bool) -> bool {
    let Some(annotation) = return_type else { return false };
    match &annotation.type_annotation {
        // `never`, `undefined` and `void` declare no return value
        TSType::TSNeverKeyword(_) | TSType::TSUndefinedKeyword(_) | TSType::TSVoidKeyword(_) => {
            false
        }
        // An assertion function (`asserts x is T`) returns nothing
        TSType::TSTypePredicate(predicate) if predicate.asserts => false,
        // Nor does a `Promise<void>`, unless any promise counts as a return
        TSType::TSTypeReference(type_ref)
            if is_promise_type_name(&type_ref.type_name)
                && is_void_promise_type_arguments(type_ref.type_arguments.as_deref()) =>
        {
            any_prom
        }
        _ => true,
    }
}

fn is_promise_type_name(type_name: &TSTypeName<'_>) -> bool {
    matches!(type_name, TSTypeName::IdentifierReference(ident) if ident.name == "Promise")
}

fn is_void_promise_type_arguments(
    type_arguments: Option<&oxc_ast::ast::TSTypeParameterInstantiation<'_>>,
) -> bool {
    type_arguments.is_some_and(|args| matches!(args.params.first(), Some(TSType::TSVoidKeyword(_))))
}

/// A `new Promise(...)` expression
fn new_promise_expression<'a>(expr: &'a Expression<'a>) -> Option<&'a NewExpression<'a>> {
    match unwrap_parens(expr) {
        Expression::NewExpression(new_expr) if matches!(&new_expr.callee, Expression::Identifier(ident) if ident.name == "Promise") => {
            Some(new_expr)
        }
        _ => None,
    }
}

fn unwrap_parens<'a>(mut expr: &'a Expression<'a>) -> &'a Expression<'a> {
    while let Expression::ParenthesizedExpression(parens) = expr {
        expr = &parens.expression;
    }
    expr
}

/// Whether a `new Promise(...)` resolves with a non-`undefined` value:
/// `true` when any promise counts, `false` for `Promise<void>` or when the
/// executor's resolver is only ever called without arguments (and never
/// passed to another function).
fn promise_filter<'a>(new_expr: &'a NewExpression<'a>, any_prom: bool) -> bool {
    if any_prom {
        return true;
    }
    if is_void_promise_type_arguments(new_expr.type_arguments.as_deref()) {
        return false;
    }

    let executor = new_expr.arguments.first().and_then(|argument| {
        let expr = match argument {
            Argument::SpreadElement(_) => return None,
            // `new Promise((resolve) => {...})`
            Argument::ArrowFunctionExpression(_) | Argument::FunctionExpression(_) => {
                argument.as_expression()?
            }
            _ => unwrap_parens(argument.as_expression()?),
        };
        match expr {
            Expression::FunctionExpression(func) => Some(Executor::Function(func)),
            Expression::ArrowFunctionExpression(arrow) => Some(Executor::Arrow(arrow)),
            _ => None,
        }
    });
    let Some(executor) = executor else { return false };

    let resolver_name = match executor {
        Executor::Function(func) => first_param_identifier_name(&func.params),
        Executor::Arrow(arrow) => first_param_identifier_name(&arrow.params),
    };
    let Some(resolver_name) = resolver_name else { return false };

    match executor {
        Executor::Function(func) => func.body.as_deref().is_some_and(|body| {
            body.statements.iter().any(|stmt| has_non_empty_resolver_call_stmt(stmt, resolver_name))
        }),
        Executor::Arrow(arrow) => match &arrow.body {
            ArrowFunctionBody::FunctionBody(body) => body
                .statements
                .iter()
                .any(|stmt| has_non_empty_resolver_call_stmt(stmt, resolver_name)),
            _ => arrow
                .body
                .as_expression()
                .is_some_and(|expr| has_non_empty_resolver_call_expr(expr, resolver_name)),
        },
    }
}

/// The executor of a `new Promise(...)` expression
enum Executor<'a> {
    Function(&'a Function<'a>),
    Arrow(&'a ArrowFunctionExpression<'a>),
}

fn first_param_identifier_name<'a>(params: &'a FormalParameters<'a>) -> Option<&'a str> {
    let first_param = params.items.first()?;
    match &first_param.pattern {
        BindingPattern::BindingIdentifier(ident) => Some(ident.name.as_str()),
        _ => None,
    }
}

/// Whether the resolver of a `Promise` executor is called with a value, or
/// passed to another function which may call it
/// <https://github.com/gajus/eslint-plugin-jsdoc/blob/main/src/utils/hasReturnValue.js>
fn has_non_empty_resolver_call_stmt(stmt: &Statement<'_>, resolver_name: &str) -> bool {
    match stmt {
        Statement::ExpressionStatement(stmt) => {
            has_non_empty_resolver_call_expr(&stmt.expression, resolver_name)
        }
        Statement::BlockStatement(block) => {
            block.body.iter().any(|stmt| has_non_empty_resolver_call_stmt(stmt, resolver_name))
        }
        Statement::ClassDeclaration(class) => class
            .body
            .body
            .iter()
            .any(|element| has_non_empty_resolver_call_class_element(element, resolver_name)),
        Statement::IfStatement(stmt) => {
            has_non_empty_resolver_call_expr(&stmt.test, resolver_name)
                || has_non_empty_resolver_call_stmt(&stmt.consequent, resolver_name)
                || stmt
                    .alternate
                    .as_ref()
                    .is_some_and(|alt| has_non_empty_resolver_call_stmt(alt, resolver_name))
        }
        Statement::DoWhileStatement(stmt) => {
            has_non_empty_resolver_call_stmt(&stmt.body, resolver_name)
        }
        Statement::WhileStatement(stmt) => {
            has_non_empty_resolver_call_stmt(&stmt.body, resolver_name)
        }
        Statement::ForInStatement(stmt) => {
            has_non_empty_resolver_call_stmt(&stmt.body, resolver_name)
        }
        Statement::ForOfStatement(stmt) => {
            has_non_empty_resolver_call_stmt(&stmt.body, resolver_name)
        }
        Statement::ForStatement(stmt) => {
            has_non_empty_resolver_call_stmt(&stmt.body, resolver_name)
        }
        Statement::LabeledStatement(stmt) => {
            has_non_empty_resolver_call_stmt(&stmt.body, resolver_name)
        }
        Statement::WithStatement(stmt) => {
            has_non_empty_resolver_call_stmt(&stmt.body, resolver_name)
        }
        Statement::SwitchStatement(stmt) => stmt.cases.iter().any(|case| {
            case.consequent.iter().any(|cons| has_non_empty_resolver_call_stmt(cons, resolver_name))
        }),
        Statement::TryStatement(stmt) => {
            stmt.block.body.iter().any(|s| has_non_empty_resolver_call_stmt(s, resolver_name))
                || stmt.handler.as_deref().is_some_and(|handler| {
                    handler
                        .body
                        .body
                        .iter()
                        .any(|s| has_non_empty_resolver_call_stmt(s, resolver_name))
                })
                || stmt.finalizer.as_deref().is_some_and(|finalizer| {
                    finalizer
                        .body
                        .iter()
                        .any(|s| has_non_empty_resolver_call_stmt(s, resolver_name))
                })
        }
        Statement::ReturnStatement(stmt) => stmt
            .argument
            .as_ref()
            .is_some_and(|arg| has_non_empty_resolver_call_expr(arg, resolver_name)),
        Statement::VariableDeclaration(decl) => decl
            .declarations
            .iter()
            .any(|declarator| has_non_empty_resolver_call_declarator(declarator, resolver_name)),
        _ => false,
    }
}

fn has_non_empty_resolver_call_declarator(
    declarator: &VariableDeclarator<'_>,
    resolver_name: &str,
) -> bool {
    has_non_empty_resolver_call_pattern(&declarator.id, resolver_name)
        || declarator
            .init
            .as_ref()
            .is_some_and(|init| has_non_empty_resolver_call_expr(init, resolver_name))
}

fn has_non_empty_resolver_call_pattern(pattern: &BindingPattern<'_>, resolver_name: &str) -> bool {
    match pattern {
        BindingPattern::ArrayPattern(pattern) => {
            pattern.elements.iter().any(|element| match element {
                ArrayPatternElement::ObjectPattern(pattern) => {
                    has_non_empty_resolver_call_in_object_pattern(pattern, resolver_name)
                }
                ArrayPatternElement::ArrayPattern(pattern) => {
                    has_non_empty_resolver_call_in_array_pattern(pattern, resolver_name)
                }
                ArrayPatternElement::AssignmentPattern(pattern) => {
                    has_non_empty_resolver_call_expr(&pattern.right, resolver_name)
                }
                _ => false,
            }) || pattern.rest.as_ref().is_some_and(|rest| {
                has_non_empty_resolver_call_pattern(&rest.argument, resolver_name)
            })
        }
        BindingPattern::ObjectPattern(pattern) => {
            has_non_empty_resolver_call_in_object_pattern(pattern, resolver_name)
        }
        // e.g. `[resolve = foo]` — only the right side may use the resolver
        BindingPattern::AssignmentPattern(pattern) => {
            has_non_empty_resolver_call_expr(&pattern.right, resolver_name)
        }
        BindingPattern::BindingIdentifier(_) => false,
    }
}

fn has_non_empty_resolver_call_in_object_pattern(
    pattern: &oxc_ast::ast::ObjectPattern<'_>,
    resolver_name: &str,
) -> bool {
    pattern
        .properties
        .iter()
        .any(|property| has_non_empty_resolver_call_pattern(&property.value, resolver_name))
        || pattern
            .rest
            .as_ref()
            .is_some_and(|rest| has_non_empty_resolver_call_pattern(&rest.argument, resolver_name))
}

fn has_non_empty_resolver_call_in_array_pattern(
    pattern: &oxc_ast::ast::ArrayPattern<'_>,
    resolver_name: &str,
) -> bool {
    pattern.elements.iter().any(|element| match element {
        ArrayPatternElement::ObjectPattern(pattern) => {
            has_non_empty_resolver_call_in_object_pattern(pattern, resolver_name)
        }
        ArrayPatternElement::ArrayPattern(pattern) => {
            has_non_empty_resolver_call_in_array_pattern(pattern, resolver_name)
        }
        ArrayPatternElement::AssignmentPattern(pattern) => {
            has_non_empty_resolver_call_expr(&pattern.right, resolver_name)
        }
        _ => false,
    }) || pattern
        .rest
        .as_ref()
        .is_some_and(|rest| has_non_empty_resolver_call_pattern(&rest.argument, resolver_name))
}

fn has_non_empty_resolver_call_class_element(
    element: &ClassElement<'_>,
    resolver_name: &str,
) -> bool {
    match element {
        ClassElement::MethodDefinition(def) => {
            property_key_has_resolver_call(&def.key, resolver_name)
                || def.value.body.as_deref().is_some_and(|body| {
                    body.statements
                        .iter()
                        .any(|stmt| has_non_empty_resolver_call_stmt(stmt, resolver_name))
                })
        }
        ClassElement::PropertyDefinition(def) => {
            property_key_has_resolver_call(&def.key, resolver_name)
                || def
                    .value
                    .as_ref()
                    .is_some_and(|value| has_non_empty_resolver_call_expr(value, resolver_name))
        }
        ClassElement::StaticBlock(block) => {
            block.body.iter().any(|stmt| has_non_empty_resolver_call_stmt(stmt, resolver_name))
        }
        _ => false,
    }
}

fn property_key_has_resolver_call(key: &PropertyKey<'_>, resolver_name: &str) -> bool {
    key.as_expression().is_some_and(|expr| has_non_empty_resolver_call_expr(expr, resolver_name))
}

fn has_non_empty_resolver_call_expr(expr: &Expression<'_>, resolver_name: &str) -> bool {
    match expr {
        Expression::ParenthesizedExpression(parens) => {
            has_non_empty_resolver_call_expr(&parens.expression, resolver_name)
        }
        Expression::ArrayExpression(array) => array.elements.iter().any(|element| match element {
            ArrayExpressionElement::SpreadElement(spread) => {
                has_non_empty_resolver_call_expr(&spread.argument, resolver_name)
            }
            element => element
                .as_expression()
                .is_some_and(|expr| has_non_empty_resolver_call_expr(expr, resolver_name)),
        }),
        Expression::ArrowFunctionExpression(arrow) => {
            has_non_empty_resolver_call_arrow(arrow, resolver_name)
        }
        Expression::FunctionExpression(func) => {
            // A nested function shadowing the resolver stops the search
            if first_param_identifier_name(&func.params) == Some(resolver_name) {
                return false;
            }
            func.body.as_deref().is_some_and(|body| {
                body.statements
                    .iter()
                    .any(|stmt| has_non_empty_resolver_call_stmt(stmt, resolver_name))
            })
        }
        Expression::AssignmentExpression(assignment) => {
            has_non_empty_resolver_call_expr(&assignment.right, resolver_name)
        }
        Expression::BinaryExpression(binary) => {
            has_non_empty_resolver_call_expr(&binary.left, resolver_name)
                || has_non_empty_resolver_call_expr(&binary.right, resolver_name)
        }
        Expression::LogicalExpression(logical) => {
            has_non_empty_resolver_call_expr(&logical.left, resolver_name)
                || has_non_empty_resolver_call_expr(&logical.right, resolver_name)
        }
        Expression::CallExpression(call) => has_non_empty_resolver_call_call(call, resolver_name),
        Expression::NewExpression(new_expr) => new_expr
            .arguments
            .iter()
            .any(|argument| has_non_empty_resolver_call_argument(argument, resolver_name)),
        Expression::ChainExpression(chain) => match &chain.expression {
            ChainElement::CallExpression(call) => {
                has_non_empty_resolver_call_call(call, resolver_name)
            }
            ChainElement::TSNonNullExpression(non_null) => {
                has_non_empty_resolver_call_expr(&non_null.expression, resolver_name)
            }
            ChainElement::ComputedMemberExpression(member) => {
                has_non_empty_resolver_call_expr(&member.object, resolver_name)
                    || has_non_empty_resolver_call_expr(&member.expression, resolver_name)
            }
            ChainElement::StaticMemberExpression(member) => {
                has_non_empty_resolver_call_expr(&member.object, resolver_name)
            }
            ChainElement::PrivateFieldExpression(member) => {
                has_non_empty_resolver_call_expr(&member.object, resolver_name)
            }
        },
        Expression::ClassExpression(class) => class
            .body
            .body
            .iter()
            .any(|element| has_non_empty_resolver_call_class_element(element, resolver_name)),
        Expression::ConditionalExpression(conditional) => {
            has_non_empty_resolver_call_expr(&conditional.test, resolver_name)
                || has_non_empty_resolver_call_expr(&conditional.consequent, resolver_name)
                || has_non_empty_resolver_call_expr(&conditional.alternate, resolver_name)
        }
        Expression::ImportExpression(import) => {
            has_non_empty_resolver_call_expr(&import.source, resolver_name)
        }
        Expression::StaticMemberExpression(member) => {
            has_non_empty_resolver_call_expr(&member.object, resolver_name)
        }
        Expression::ComputedMemberExpression(member) => {
            has_non_empty_resolver_call_expr(&member.object, resolver_name)
                || has_non_empty_resolver_call_expr(&member.expression, resolver_name)
        }
        Expression::PrivateFieldExpression(member) => {
            has_non_empty_resolver_call_expr(&member.object, resolver_name)
        }
        Expression::ObjectExpression(object) => {
            object.properties.iter().any(|property| match property {
                ObjectPropertyKind::ObjectProperty(property) => {
                    property_key_has_resolver_call(&property.key, resolver_name)
                        || has_non_empty_resolver_call_expr(&property.value, resolver_name)
                }
                ObjectPropertyKind::MethodProperty(property) => {
                    property_key_has_resolver_call(&property.key, resolver_name)
                        || property.value.body.as_deref().is_some_and(|body| {
                            body.statements
                                .iter()
                                .any(|stmt| has_non_empty_resolver_call_stmt(stmt, resolver_name))
                        })
                }
                ObjectPropertyKind::SpreadProperty(spread) => {
                    has_non_empty_resolver_call_expr(&spread.argument, resolver_name)
                }
            })
        }
        Expression::SequenceExpression(sequence) => sequence
            .expressions
            .iter()
            .any(|expr| has_non_empty_resolver_call_expr(expr, resolver_name)),
        Expression::TemplateLiteral(template) => {
            template_has_resolver_call(template, resolver_name)
        }
        Expression::TaggedTemplateExpression(tagged) => {
            template_has_resolver_call(&tagged.quasi, resolver_name)
        }
        Expression::UnaryExpression(unary) => {
            has_non_empty_resolver_call_expr(&unary.argument, resolver_name)
        }
        Expression::AwaitExpression(await_expr) => {
            has_non_empty_resolver_call_expr(&await_expr.argument, resolver_name)
        }
        Expression::YieldExpression(yield_expr) => yield_expr
            .argument
            .as_ref()
            .is_some_and(|argument| has_non_empty_resolver_call_expr(argument, resolver_name)),
        _ => false,
    }
}

fn has_non_empty_resolver_call_arrow(
    arrow: &ArrowFunctionExpression<'_>,
    resolver_name: &str,
) -> bool {
    // A nested arrow shadowing the resolver stops the search
    if first_param_identifier_name(&arrow.params) == Some(resolver_name) {
        return false;
    }
    match &arrow.body {
        ArrowFunctionBody::FunctionBody(body) => {
            body.statements.iter().any(|stmt| has_non_empty_resolver_call_stmt(stmt, resolver_name))
        }
        _ => arrow
            .body
            .as_expression()
            .is_some_and(|expr| has_non_empty_resolver_call_expr(expr, resolver_name)),
    }
}

/// The resolver is called with an argument (an explicit `undefined` counts),
/// or is passed to another function which may call it
fn has_non_empty_resolver_call_call(call: &CallExpression<'_>, resolver_name: &str) -> bool {
    if let Expression::Identifier(ident) = unwrap_parens(&call.callee)
        && ident.name == resolver_name
        && (call.arguments.len() > 1 || !call.arguments.is_empty())
    {
        return true;
    }
    call.arguments
        .iter()
        .any(|argument| has_non_empty_resolver_call_argument(argument, resolver_name))
}

fn has_non_empty_resolver_call_argument(argument: &Argument<'_>, resolver_name: &str) -> bool {
    match argument {
        // Being passed to another function (which might invoke it)
        Argument::Identifier(ident) if ident.name == resolver_name => true,
        Argument::SpreadElement(spread) => {
            has_non_empty_resolver_call_expr(&spread.argument, resolver_name)
        }
        argument => argument
            .as_expression()
            .is_some_and(|expr| has_non_empty_resolver_call_expr(expr, resolver_name)),
    }
}

fn template_has_resolver_call(
    template: &oxc_ast::ast::TemplateLiteral<'_>,
    resolver_name: &str,
) -> bool {
    template.expressions.iter().any(|expr| has_non_empty_resolver_call_expr(expr, resolver_name))
}

fn is_constructor_function(node: &AstNode<'_>, ctx: &LintContext<'_>) -> bool {
    let parent = ctx.nodes().parent_node(node.id());
    matches!(
        parent.kind(),
        AstKind::MethodDefinition(method) if method.kind == MethodDefinitionKind::Constructor
    )
}

/// Whether the JSDoc of the enclosing class has the given tag
fn class_has_tag(node: &AstNode<'_>, ctx: &LintContext<'_>, tag: &str) -> bool {
    let mut current = node;
    loop {
        let parent = ctx.nodes().parent_node(current.id());
        match parent.kind() {
            AstKind::Class(_) => {
                return ctx.jsdoc().get_one_by_node(ctx.nodes(), parent).is_some_and(|jsdoc| {
                    jsdoc.tags().iter().any(|t| t.kind.parsed().eq_ignore_ascii_case(tag))
                });
            }
            AstKind::Program(_) => return false,
            _ if parent.id() == current.id() => return false,
            _ => current = parent,
        }
    }
}

/// The preferred name of the `returns` tag: user preference first, then the
/// mode-dependent default (`@return` in `closure` mode)
fn preferred_returns_tag_name(settings: &JSDocPluginSettings) -> String {
    if settings.has_tag_name_preference_value("returns") {
        return "returns".to_string();
    }
    if let Some(replacement) = settings.tag_name_preference_replacement("returns") {
        return replacement.to_string();
    }
    match settings.mode {
        JSDocMode::Closure | JSDocMode::Permissive => "return".to_string(),
        JSDocMode::TypeScript | JSDocMode::Jsdoc => "returns".to_string(),
    }
}

/// Resolve the canonical name of a tag, following `tagNamePreference` and the
/// mode-dependent aliases (`return`/`returns`)
fn canonical_tag_name(kind: &str, settings: &JSDocPluginSettings) -> String {
    if settings.has_tag_name_preference_value(kind) {
        return kind.to_string();
    }
    if let Some(replacement) = settings.tag_name_preference_replacement(kind) {
        return replacement.to_string();
    }
    match (settings.mode, kind) {
        (JSDocMode::Closure | JSDocMode::Permissive, "returns") => "return".to_string(),
        (JSDocMode::TypeScript | JSDocMode::Jsdoc, "return") => "returns".to_string(),
        _ => kind.to_string(),
    }
}

/// Whether the type documents that the function may return `undefined`:
/// the type is `undefined`, `void`, `*` or `any`, a top-level union member is
/// `undefined` or `void`, or a name defined by a tag such as `@typedef`
/// resolves to one of those
fn may_return_undefined(type_str: &str, ctx: &LintContext<'_>) -> bool {
    if matches!(type_str, "undefined" | "void" | "*" | "any") {
        return true;
    }

    // Unwrap the type level node, e.g. `(SomeType|void)` -> `SomeType|void`
    let mut type_str = type_str;
    while let Some(inner) = strip_parentheses(type_str) {
        type_str = inner;
    }

    if let Some(members) = split_top_level_union(type_str) {
        members.iter().any(|member| union_member_may_be_undefined(member.trim(), ctx))
    } else {
        union_member_may_be_undefined(type_str, ctx)
    }
}

fn union_member_may_be_undefined(member: &str, ctx: &LintContext<'_>) -> bool {
    if member == "undefined" || member == "void" {
        return true;
    }
    is_type_name(member)
        && find_namepath_defining_tag_type(member, ctx)
            .is_some_and(|typedef_type| type_may_be_undefined(&typedef_type))
}

/// Like [`may_return_undefined`], but for a referenced `@typedef` type
/// (a single level, without resolving further references)
fn type_may_be_undefined(type_str: &str) -> bool {
    if matches!(type_str, "undefined" | "void" | "*" | "any") {
        return true;
    }
    split_top_level_union(type_str).is_some_and(|members| {
        members.iter().any(|member| matches!(member.trim(), "undefined" | "void"))
    })
}

/// `Some(inner)` when the whole string is wrapped in parentheses, `(a|b)` -> `a|b`
fn strip_parentheses(type_str: &str) -> Option<&str> {
    let bytes = type_str.as_bytes();
    if bytes.first() != Some(&b'(') || bytes.last() != Some(&b')') {
        return None;
    }
    let mut depth = 0usize;
    for (idx, &byte) in bytes.iter().enumerate() {
        match byte {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return (idx + 1 == type_str.len())
                        .then(|| type_str[1..type_str.len() - 1].trim());
                }
            }
            _ => {}
        }
    }
    None
}

/// Split `a|b` on top-level `|`, respecting brackets. `None` when not a union.
fn split_top_level_union(type_str: &str) -> Option<Vec<&str>> {
    let mut depth = 0usize;
    let mut members = Vec::new();
    let mut start = 0usize;
    let mut has_split = false;
    for (idx, char) in type_str.char_indices() {
        match char {
            '(' | '{' | '[' | '<' => depth += 1,
            ')' | '}' | ']' | '>' => depth = depth.saturating_sub(1),
            '|' if depth == 0 => {
                has_split = true;
                members.push(&type_str[start..idx]);
                start = idx + 1;
            }
            _ => {}
        }
    }
    if !has_split {
        return None;
    }
    members.push(&type_str[start..]);
    Some(members)
}

fn is_type_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().all(|char| char.is_ascii_alphanumeric() || matches!(char, '_' | '$' | '.'))
        && name.chars().next().is_some_and(|char| !char.is_ascii_digit())
}

/// The type of a `@typedef`-like tag which defines `name`, if present in the document
fn find_namepath_defining_tag_type(name: &str, ctx: &LintContext<'_>) -> Option<String> {
    ctx.jsdoc()
        .iter_all()
        .flat_map(JSDoc::tags)
        .filter(|tag| {
            NAMEPATH_DEFINING_TAG_NAMES
                .iter()
                .any(|tag_name| tag.kind.parsed().eq_ignore_ascii_case(tag_name))
        })
        .find_map(|tag| {
            let (type_part, name_part, _) = tag.type_name_comment();
            let type_part = type_part?;
            if name_part?.parsed() == name { Some(type_part.parsed().to_string()) } else { None }
        })
}

/// Whether the type contains an `asserts` keyword followed by whitespace
fn has_asserts_keyword(type_str: &str) -> bool {
    let mut search = type_str;
    while let Some(idx) = search.find("asserts") {
        if search[idx + "asserts".len()..].starts_with(char::is_whitespace) {
            return true;
        }
        search = &search[idx + 1..];
    }
    false
}
#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("
                      /**
                       * @returns Foo.
                       */
                      function quux () {
            
                        return foo;
                      }
                  ", None, None),
("
                      /**
                       * @returns {string} Foo.
                       */
                      function quux () {
            
                        return foo;
                      }
                  ", None, None),
("
                      /**
                       *
                       */
                      function quux () {
                      }
                  ", None, None),
("
                      /**
                       * @returns {SomeType} Foo.
                       */
                      const quux = () => foo;
                  ", None, None),
("
                      /**
                       * @returns {undefined} Foo.
                       */
                      function quux () {}
                  ", None, None),
("
                      /**
                       * @returns { void } Foo.
                       */
                      function quux () {}
                  ", None, None),
("
                      /**
                       * @returns {Promise<void>}
                       */
                      async function quux() {}
                  ", None, None), // { "ecmaVersion": 8, },
("
                      /**
                       * @returns {Promise<void>}
                       */
                      const quux = async function () {}
                  ", None, None), // { "ecmaVersion": 8, },
("
                      /**
                       * @returns {Promise<void>}
                       */
                      const quux = async () => {}
                  ", None, None), // { "ecmaVersion": 8, },
("
                      /**
                       * @param ms time in millis
                       * @returns {Promise<void>}
                       */
                      export const sleep = (ms: number) =>
                        new Promise<void>((res) => setTimeout(res, ms));
                  ", None, None), // { "parser": typescriptEslintParser, },
("
                      /**
                       * @returns Foo.
                       * @abstract
                       */
                      function quux () {
                        throw new Error('must be implemented by subclass!');
                      }
                  ", None, None),
("
                      /**
                       * @returns Foo.
                       * @virtual
                       */
                      function quux () {
                        throw new Error('must be implemented by subclass!');
                      }
                  ", None, None),
("
                      /**
                       * @returns Foo.
                       * @constructor
                       */
                      function quux () {
                      }
                  ", None, None),
("
                      /**
                       * @interface
                       */
                      class Foo {
                        /**
                         * @returns {string}
                         */
                        bar () {
                        }
                      }
                  ", None, None),
("
                      /**
                       * @record
                       */
                      class Foo {
                        /**
                         * @returns {string}
                         */
                        bar () {
                        }
                      }
                  ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "closure", }, } }))),
("
                      /**
                       * @returns {undefined} Foo.
                       */
                      function quux () {
                      }
                  ", None, None),
("
                      /**
                       * @returns {void} Foo.
                       */
                      function quux () {
                      }
                  ", None, None),
("
                      /**
                       * @returns {void} Foo.
                       */
                      function quux () {
                        return undefined;
                      }
                  ", None, None),
("
                      /**
                       * @returns {never} Foo.
                       */
                      function quux () {
                      }
                  ", None, None),
("
                      /**
                       * @returns {void} Foo.
                       */
                      function quux () {
                        return;
                      }
                  ", None, None),
("
                      /**
                       *
                       */
                      function quux () {
                        return undefined;
                      }
                  ", None, None),
("
                      /**
                       *
                       */
                      function quux () {
                        return;
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        try {
                          return true;
                        } catch (err) {
                        }
                        return true;
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        try {
                        } finally {
                          return true;
                        }
                        return true;
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        try {
                          something();
                        } catch (err) {
                          return true;
                        }
                        return true;
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        switch (true) {
                        case 'abc':
                          return true;
                        }
                        return true;
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        for (const i of abc) {
                          return true;
                        }
                        return true;
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        for (const a in b) {
                          return true;
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        for (const a of b) {
                          return true;
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        loop: for (const a of b) {
                          return true;
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        for (let i=0; i<n; i+=1) {
                          return true;
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        while(true) {
                          return true
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        do {
                          return true
                        }
                        while(true)
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        if (true) {
                          return true;
                        }
                        return true;
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        var a = {};
                        with (a) {
                          return true;
                        }
                      }
                  ", None, None), // { "sourceType": "script", },
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        if (true) {
                          return true;
                        } else {
                          return true;
                        }
                        return true;
                      }
                  ", None, None),
("
                      /**
                       * @returns {Promise<number>}
                       */
                      async function quux() {
                        return 5;
                      }
                  ", None, None), // { "ecmaVersion": 8, },
("
                      /**
                       * @returns {Promise<number>}
                       */
                      async function quux() {
                        return 5;
                      }
                  ", Some(serde_json::json!([ { "exemptAsync": false, }, ])), None), // { "ecmaVersion": 8, },
("
                      /**
                       * @returns {Promise<void>}
                       */
                      function quux() {
                        return new Promise((resolve, reject) => {
                          setTimeout(() => {
                            resolve(true);
                          });
                        })
                      }
                  ", Some(serde_json::json!([ { "exemptAsync": false, }, ])), None),
("
                    /**
                     * Description.
                     * @returns {void}
                     */
                    async function foo() {
                      return new Promise(resolve => resolve());
                    }
                  ", Some(serde_json::json!([ { "reportMissingReturnForUndefinedTypes": true, }, ])), None), // { "ecmaVersion": 8, },
("
                      /**
                       * @returns { void } Foo.
                       */
                      function quux () {
                        return undefined;
                      }
                  ", Some(serde_json::json!([ { "reportMissingReturnForUndefinedTypes": true, }, ])), None),
("
                      /**
                       * @returns { string } Foo.
                       */
                      function quux () {
                        return 'abc';
                      }
                  ", Some(serde_json::json!([ { "reportMissingReturnForUndefinedTypes": true, }, ])), None),
("
                      /**
                       * @returns {IterableIterator<any>}
                       */
                      function * quux() {}
                  ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "typescript", }, } }))), // { "ecmaVersion": 8, },
("
                      /**
                       * @returns {IterableIterator<any>}
                       */
                      function * quux() {}
                  ", Some(serde_json::json!([ { "exemptGenerators": true, }, ])), Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "jsdoc", }, } }))), // { "ecmaVersion": 8, },
("
                  /**
                   * @param {unknown} val
                   * @returns { asserts val is number }
                   */
                  function assertNumber(val) {
                    assert(typeof val === 'number');
                  }
                  ", None, None),
("
                  /**
                   * Reads a test fixture.
                   *
                   * @param path The path to resolve relative to the fixture base. It will be normalized for the
                   * operating system.
                   *
                   * @returns The file contents as buffer.
                   */
                  export function readFixture(path: string): Promise<Buffer>;
                  ", None, None), // { "parser": typescriptEslintParser, },
("
                  /**
                   * Reads a test fixture.
                   *
                   * @param path The path to resolve relative to the fixture base. It will be normalized for the
                   * operating system.
                   *
                   * @returns {SomeType} The file contents as buffer.
                   */
                  export function readFixture(path: string): Promise<Buffer>;
                  ", None, None), // { "parser": typescriptEslintParser, },
("
                  /**
                   * Reads a test fixture.
                   *
                   * @param path The path to resolve relative to the fixture base. It will be normalized for the
                   * operating system.
                   *
                   * @returns The file contents as buffer.
                   */
                  export function readFixture(path: string): Promise<Buffer> {
                    return new Promise(() => {});
                  }
                  ", None, None), // { "parser": typescriptEslintParser, },
("
                  /**
                   * Reads a test fixture.
                   *
                   * @param path The path to resolve relative to the fixture base. It will be normalized for the
                   * operating system.
                   *
                   * @returns {void} The file contents as buffer.
                   */
                  export function readFixture(path: string);
                  ", None, None), // { "parser": typescriptEslintParser, },
("
                  /**
                   * @returns {SomeType}
                   */
                  function quux (path) {
                    if (true) {
                      return 5;
                    }
                    return 15;
                  };
                  ", None, None),
("
                  /**
                   * @returns {SomeType} Foo.
                   */
                  const quux = () => new Promise((resolve) => {
                    resolve(3);
                  });
                  ", None, None),
("
                  /**
                   * @returns {SomeType} Foo.
                   */
                  const quux = function () {
                    return new Promise((resolve) => {
                      resolve(3);
                    });
                  };
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        if (true) {
                          return true;
                        }
            
                        throw new Error('Fail');
                      }
                  ", None, None),
(r#"
                  /**
                   * @returns Baz.
                   */
                  function foo() {
                      switch (true) {
                          default:
                              switch (false) {
                                  default: break;
                              }
                              return "baz";
                      }
                  };
                  "#, None, None),
("
                  /**
                   * Return a V1 style query identifier.
                   *
                   * @param {string} id - The query identifier.
                   * @returns {string} V1 style query identifier.
                   */
                  function v1QueryId(id) {
                      switch (id) {
                          case 'addq':
                          case 'aliq':
                          case 'locq':
                              return id.substring(3);
                          case 'lost':
                              return id.substring(4);
                          default:
                              return id;
                      }
                  }
                  ", None, None),
("
                  /**
                   * Parses the required header fields for the given SIP message.
                   *
                   * @param {string} logPrefix - The log prefix.
                   * @param {string} sipMessage - The SIP message.
                   * @param {string[]} headers - The header fields to be parsed.
                   * @returns {object} Object with parsed header fields.
                   */
                  function parseSipHeaders(logPrefix, sipMessage, headers) {
                      try {
                          return esappSip.parseHeaders(sipMessage, headers);
                      } catch (err) {
                          logger.error(logPrefix, 'Failed to parse');
                          return {};
                      }
                  }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        try {
                        } catch (error) {
                        } finally {
                          return true;
                        }
                      }
                  ", None, None),
("
                  /** Returns true.
                   *
                   * @returns {boolean} true
                   */
                  function getTrue() {
                    try {
                      return true;
                    } finally {
                      console.log('returning...');
                    }
                  }
                  ", None, None),
("
                  /**
                   * Maybe return a boolean.
                   * @returns {boolean|void} true, or undefined.
                   */
                  function maybeTrue() {
                    if (Math.random() > 0.5) {
                      return true;
                    }
                  }
                  ", None, None),
("
                  /**
                   * @param {string} name
                   *
                   * @typedef {void | { loadTime: number; runTime: number; totalTime: number }} PerfResult
                   * @returns {PerfResult} Perf result
                   */
                  const perfCase = name => {
                    const loadStartTime = performance.now();
            
                    let syncFn;
            
                    try {
                      syncFn = require(`./${name}.cjs`);
                    } catch {
                      return;
                    }
            
                    const loadTime = performance.now() - loadStartTime;
            
                    let i = RUN_TIMES;
            
                    const runStartTime = performance.now();
            
                    while (i-- > 0) {
                      syncFn(__filename);
                    }
            
                    const runTime = performance.now() - runStartTime;
            
                    return {
                      loadTime,
                      runTime,
                      totalTime: runTime + loadTime,
                    };
                  };
                  ", None, None),
("
                  /**
                   * Maybe return a boolean.
                   * @return {boolean|void} true, or undefined.
                   */
                  function maybeTrue() {
                    if (Math.random() > 0.5) {
                      return true;
                    }
                  }
                  ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "permissive", }, } }))),
("
                  /**
                   * @typedef {void | { ok: boolean }} MaybeResult
                   */
            
                  /**
                   * @returns {MaybeResult} Result.
                   */
                  const maybeResult = () => {
                    if (Math.random() > 0.5) {
                      return { ok: true };
                    }
                  };
                  ", None, None),
("
                  /**
                   * @typedef {void | { ok: boolean }} MaybeResult
                   */
            
                  /**
                   * @returns {MaybeResult} Result.
                   */
                  const maybeResult = () => {
                    if (Math.random() > 0.5) {
                      return { ok: true };
                    }
                  };
                  ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "permissive", }, } }))),
("
                  /**
                   * @returns {MaybeResult} Result.
                   */
                  const maybeResult = () => {
                    if (Math.random() > 0.5) {
                      return { ok: true };
                    }
                  };
            
                  /**
                   * @typedef {void | { ok: boolean }} MaybeResult
                   */
                  ", None, None),
("
                  /**
                   * @typedef {undefined | { ok: boolean }} MaybeResult
                   */
            
                  /**
                   * @returns {MaybeResult|string} Result.
                   */
                  const maybeResult = () => {
                    if (Math.random() > 0.5) {
                      return { ok: true };
                    }
                  };
                  ", None, None),
("
                  /**
                   * @typedef {{ ok: boolean }} MaybeResult
                   */
            
                  /**
                   * @returns {MaybeResult|void} Result.
                   */
                  const maybeResult = () => {
                    if (Math.random() > 0.5) {
                      return { ok: true };
                    }
                  };
                  ", None, None),
("
                  /**
                   * @typedef {{ ok: boolean }} MaybeResult
                   */
            
                  /**
                   * @returns {(MaybeResult|void)} Result.
                   */
                  const maybeResult = () => {
                    if (Math.random() > 0.5) {
                      return { ok: true };
                    }
                  };
                  ", None, None),
("
                  /**
                   * @typedef {{ ok: boolean }} MaybeResult
                   */
            
                  /**
                   * @returns {(MaybeResult|undefined)} Result.
                   */
                  const maybeResult = () => {
                    if (Math.random() > 0.5) {
                      return { ok: true };
                    }
                  };
                  ", None, None),
("
                  /**
                   * @param {AST} astNode
                   * @returns {AST}
                   */
                  const getTSFunctionComment = function (astNode) {
                    switch (greatGrandparent.type) {
                    case 'VariableDeclarator':
                      if (greatGreatGrandparent.type === 'VariableDeclaration') {
                        return greatGreatGrandparent;
                      }
            
                    default:
                      return astNode;
                    }
                  };
                  ", None, None),
("
                  const f =
                    /**
                     * Description.
                     *
                     * @returns Result.
                     */
                    () => {
                      return function () {};
                    };
                  ", None, None),
(r#"
                  /**
                   * Description.
                   *
                   * @returns Result.
                   */
                  export function f(): string {
                    return "";
            
                    interface I {}
                  }
                  "#, None, None), // { "parser": typescriptEslintParser, },
("
                  /**
                   * @param {boolean} bar A fun variable.
                   * @returns {*} Anything at all!
                   */
                  function foo( bar ) {
                    if ( bar ) {
                      return functionWithUnknownReturnType();
                    }
                  }
                  ", None, None),
(r#"
                  /**
                   * @returns Baz.
                   */
                  function foo() {
                      switch (true) {
                          default:
                              switch (false) {
                                  default: return;
                              }
                              return "baz";
                      }
                  };
                  "#, None, None),
("
                  /**
                   * @returns
                   */
                  const quux = (someVar) => {
                    if (someVar) {
                      return true;
                    }
                  };
              ", None, None),
("
                    /**
                     * @returns {number}
                     */
                    function foo() {
                      while (true) {
                        const n = Math.random();
                        if (n < 0.5) {
                          return n;
                        }
                      }
                    }
                  ", None, None),
("
                    /**
                     * @returns {number}
                     */
                    function foo() {
                      for (;;) {
                        const n = Math.random();
                        if (n < 0.5) {
                          return n;
                        }
                      }
                    }
                  ", None, None),
("
                  /**
                   * Maybe return undefined.
                   * @returns {{bar: string, [Symbol.dispose](): void}|void} true, or undefined.
                   */
                  function maybeTrue() {
                    if (Math.random() > 0.5) {
                      return true;
                    }
                  }
                  ", None, None),
("
                      /**
                       * @returns {string}
                       */
                      function quux (kind) {
                        switch (kind) {
                        case 'a': {
                          return 'a';
                        }
                        default: {
                          return 'other';
                        }
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {string}
                       */
                      function quux (kind) {
                        switch (kind) {
                        case 'a':
                          for (const item of kind) {
                            break;
                          }
            
                          return 'a';
                        default:
                          return 'other';
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {string}
                       */
                      function quux (kind) {
                        switch (kind) {
                        case 'a':
                          try {
                            log(kind);
                          } finally {
                            log(kind);
                          }
            
                        default:
                          return 'other';
                        }
                      }
                  ", None, None)
    ];

    let fail = vec![
        ("
                      /**
                       * @returns
                       */
                      function quux (foo) {
            
                      }
                  ", None, None),
("
                      /**
                       * @return
                       */
                      function quux (foo) {
            
                      }
                  ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "tagNamePreference": { "returns": "return", }, }, } }))),
("
                        /**
                         * @returns
                         */
                        const quux = () => {}
                    ", None, None),
("
                      /**
                       * @returns {undefined} Foo.
                       * @returns {String} Foo.
                       */
                      function quux () {
            
                        return foo;
                      }
                    ", None, None),
("
                  const language = {
                    /**
                     * @param {string} name
                     * @returns {string}
                     */
                    get name() {
                      this._name = name;
                    }
                  }
                  ", None, None),
("
                      class Foo {
                        /**
                         * @returns {string}
                         */
                        bar () {
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns
                       */
                      function quux () {
            
                      }
                  ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "tagNamePreference": { "returns": false, }, }, } }))),
("
                    /**
                     * @returns {string}
                     */
                    function f () {
                      function g() {
                        return 'foo'
                      }
            
                      () => {
                        return 5
                      }
                    }
                  ", None, None),
("
                      /**
                       * @returns {Promise<void>}
                       */
                      async function quux() {}
                  ", Some(serde_json::json!([ { "exemptAsync": false, }, ])), None), // { "ecmaVersion": 8, },
("
                      /**
                       * @returns {IterableIterator<any>}
                       */
                      function * quux() {}
                  ", None, Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "jsdoc", }, } }))), // { "ecmaVersion": 8, },
("
                      /**
                       * @returns {IterableIterator<any>}
                       */
                      function * quux() {}
                  ", Some(serde_json::json!([ { "exemptGenerators": false, }, ])), Some(serde_json::json!({ "settings": { "jsdoc": { "mode": "typescript", }, } }))), // { "ecmaVersion": 8, },
("
                      /**
                       * @returns {Promise<void>}
                       */
                      function quux() {
                        return new Promise((resolve, reject) => {})
                      }
                  ", Some(serde_json::json!([ { "exemptAsync": false, }, ])), None),
("
                      /**
                       * @returns {Promise<void>}
                       */
                      function quux() {
                        return new Promise((resolve, reject) => {
                          setTimeout(() => {
                            resolve();
                          });
                        })
                      }
                  ", Some(serde_json::json!([ { "exemptAsync": false, }, ])), None),
("
                      /**
                       * @returns {Promise<void>}
                       */
                      const quux = () => new Promise((resolve, reject) => {
                        setTimeout(() => {
                          resolve();
                        });
                      });
                  ", Some(serde_json::json!([ { "exemptAsync": false, }, ])), None),
("
                    /**
                     * Description.
                     * @returns {SomeType}
                     */
                    async function foo() {
                      return new Promise(resolve => resolve());
                    }
                  ", Some(serde_json::json!([ { "exemptAsync": false, }, ])), None), // { "ecmaVersion": 8, },
("
                    /**
                     * Description.
                     * @returns {void}
                     */
                    async function foo() {
                      return new Promise(resolve => resolve());
                    }
                  ", Some(serde_json::json!([ { "exemptAsync": false, "reportMissingReturnForUndefinedTypes": true, }, ])), None), // { "ecmaVersion": 8, },
("
                      /**
                       * @returns { void } Foo.
                       */
                      function quux () {}
                  ", Some(serde_json::json!([ { "reportMissingReturnForUndefinedTypes": true, }, ])), None),
("
                      /**
                       * @returns {never} Foo.
                       */
                      function quux () {
                        return undefined;
                      }
                  ", None, None),
("
                      /**
                       * @returns {never}
                       */
                      function quux (foo) {
                        return foo;
                      }
                  ", None, None),
("
                  /**
                   * Reads a test fixture.
                   *
                   * @param path The path to resolve relative to the fixture base. It will be normalized for the
                   * operating system.
                   *
                   * @returns The file contents as buffer.
                   */
                  export function readFixture(path: string): void;
                  ", None, None), // { "parser": typescriptEslintParser, },
("
                  /**
                   * Reads a test fixture.
                   *
                   * @param path The path to resolve relative to the fixture base. It will be normalized for the
                   * operating system.
                   *
                   * @returns The file contents as buffer.
                   */
                  export function readFixture(path: string);
                  ", None, None), // { "parser": typescriptEslintParser, },
("
                  /**
                   * @returns {SomeType}
                   */
                  function quux (path) {
                    if (true) {
                      return;
                    }
                    return 15;
                  };
                  ", None, None),
("
                  /**
                   * Reads a test fixture.
                   *
                   * @param path The path to resolve relative to the fixture base. It will be normalized for the
                   * operating system.
                   *
                   * @returns The file contents as buffer.
                   */
                  export function readFixture(path: string): void {
                    return;
                  };
                  ", None, None), // { "parser": typescriptEslintParser, },
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        if (true) {
                          return true;
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        if (true) {
                        } else {
                          return;
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux (someVar) {
                        switch (someVar) {
                        case 1:
                          return true;
                        case 2:
                          return;
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {boolean}
                       */
                      const quux = (someVar) => {
                        if (someVar) {
                          return true;
                        }
                      };
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        try {
                          return true;
                        } catch (error) {
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        try {
                          return true;
                        } catch (error) {
                          return true;
                        } finally {
                          return;
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        if (true) {
                          throw new Error('abc');
                        }
            
                        throw new Error('def');
                      }
                  ", None, None),
("
                      /**
                       * @returns {true}
                       */
                      function quux () {
                        if (true) {
                          return true;
                        }
            
                        const a = () => {};
                      }
                  ", None, None),
(r#"
                  /**
                   * @returns {SomeType} Baz.
                   */
                  function foo() {
                      switch (true) {
                          default:
                              switch (false) {
                                  default: return;
                              }
                              return "baz";
                      }
                  };
                  "#, None, None),
("
                    /**
                     * @returns {number}
                     */
                    function foo() {
                      let n = 1;
                      while (n > 0.5) {
                        n = Math.random();
                        if (n < 0.2) {
                          return n;
                        }
                      }
                    }
                  ", None, None),
("
                      /**
                       * @returns {number}
                       */
                      async function quux (foo) {
            
                      }
                  ", Some(serde_json::json!([ { "exemptAsync": false, }, ])), None),
("
                  /**
                   * @typedef {{ ok: boolean }} MaybeResult
                   */
            
                  /**
                   * @returns {MaybeResult} Result.
                   */
                  const maybeResult = () => {
                    if (Math.random() > 0.5) {
                      return;
                    }
                  };
                  ", None, None),
("
                  /**
                   * @typedef {{ ok: boolean }} MaybeResult
                   */
            
                  /**
                   * @returns {MaybeResult|string} Result.
                   */
                  const maybeResult = () => {
                    if (Math.random() > 0.5) {
                      return;
                    }
                  };
                  ", None, None),
("
                  /**
                   * @typedef {{ ok: boolean }} MaybeResult
                   */
            
                  /**
                   * @returns {Array<MaybeResult|void>} Result.
                   */
                  const maybeResult = () => {
                    if (Math.random() > 0.5) {
                      return;
                    }
                  };
                  ", None, None),
("
                      /**
                       * @returns {string}
                       */
                      function quux (kind) {
                        switch (kind) {
                        case 'a': {
                          log(kind);
                          break;
                        }
                        default:
                          return 'other';
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {string}
                       */
                      function quux (kind) {
                        switch (kind) {
                        case 'a':
                          if (log(kind)) {
                            break;
                          }
            
                          return 'a';
                        default:
                          return 'other';
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {string}
                       */
                      function quux (kind) {
                        switch (kind) {
                        case 'a':
                          if (log(kind)) {
                            return 'a';
                          } else {
                            break;
                          }
            
                        default:
                          return 'other';
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {string}
                       */
                      function quux (kind) {
                        switch (kind) {
                        case 'a':
                          try {
                            break;
                          } catch {
                            log(kind);
                          }
            
                        default:
                          return 'other';
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {string}
                       */
                      function quux (kind) {
                        switch (kind) {
                        case 'a':
                          try {
                            log(kind);
                          } catch {
                            break;
                          }
            
                        default:
                          return 'other';
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {string}
                       */
                      function quux (kind) {
                        switch (kind) {
                        case 'a':
                          return 'a';
                        default:
                          log(kind);
                        }
                      }
                  ", None, None),
("
                      /**
                       * @returns {string}
                       */
                      function quux (kind) {
                        switch (kind) {
                        }
                      }
                  ", None, None),
("
                    /**
                     * Logs.
                     * @return {number} One.
                     */
                    function log () {
                      console.log(1);
                    }
                  ", None, None)
    ];

    Tester::new(RequireReturnsCheck::NAME, RequireReturnsCheck::PLUGIN, pass, fail)
        .test_and_snapshot();
}
