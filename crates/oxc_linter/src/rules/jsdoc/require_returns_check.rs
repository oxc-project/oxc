use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{
    AstKind,
    ast::{
        Argument, ArrayExpressionElement, ArrowFunctionExpression, AssignmentTarget,
        BindingPattern, ChainElement, ClassElement, Expression, Function, FunctionType,
        MethodDefinitionKind, NewExpression, ObjectPropertyKind, PropertyKey, Statement, TSType,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;
use oxc_span::Span;

use crate::{
    AstNode,
    config::{JSDocPluginMode, JSDocPluginSettings},
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{get_function_nearest_jsdoc_node, should_ignore_as_internal, should_ignore_as_private},
};

fn multiple_returns_diagnostic(span: Span, tag_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("Found more than one @{tag_name} declaration."))
        .with_help(format!("Keep a single `@{tag_name}` tag."))
        .with_label(span)
}

fn never_with_return_diagnostic(span: Span, tag_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "JSDoc @{tag_name} declaration set with \"never\" but return expression is present in function."
    ))
    .with_help(format!("Remove the return expression or change the `@{tag_name}` type."))
    .with_label(span)
}

fn async_native_type_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(
        "Function is async or otherwise returns a Promise but the return type is a native type.",
    )
    .with_help("Document the return type as a `Promise`.")
    .with_label(span)
}

fn missing_return_diagnostic(span: Span, tag_name: &str) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "JSDoc @{tag_name} declaration present but return expression not available in function."
    ))
    .with_help(format!("Return a value from the function or remove the `@{tag_name}` tag."))
    .with_label(span)
}

fn blocked_tag_diagnostic(span: Span, message: &str) -> OxcDiagnostic {
    // eslint-plugin-jsdoc's default message has no trailing period.
    let message =
        if message == "Unexpected tag `@returns`." { "Unexpected tag `@returns`" } else { message };
    OxcDiagnostic::warn(message.to_string()).with_help("Remove the blocked tag.").with_label(span)
}

#[derive(Debug, Default, Clone, Deserialize)]
pub struct RequireReturnsCheck(Box<RequireReturnsCheckConfig>);

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct RequireReturnsCheckConfig {
    /// Whether to skip `async` functions and functions that return a `Promise`
    /// without a resolved value.
    ///
    /// Set it to `false` to report `async` functions that lack an explicit
    /// (non-`undefined`) `return` when a `@returns` tag is present.
    exempt_async: bool,
    /// Whether to skip generators, which may document an `IterableIterator`
    /// with `@returns` without a `return` statement.
    ///
    /// Defaults to `true` when `settings.jsdoc.mode` is `"typescript"` (the
    /// default), and `false` otherwise.
    exempt_generators: Option<bool>,
    /// Whether to report `async` functions whose `@returns` type is a native
    /// type such as `number` instead of a `Promise`.
    no_native_types: bool,
    /// Whether to report a missing return value even when the `@returns` type is
    /// `void` or `undefined` (including as a union member).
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

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires a return statement in the function body if a `@returns` tag is
    /// specified in the JSDoc comment, and reports if multiple `@returns` tags
    /// are present.
    ///
    /// ### Why is this bad?
    ///
    /// A `@returns` tag that does not match the function body misleads readers
    /// about what the function produces.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// /** @returns {string} */
    /// function quux() {}
    ///
    /// /**
    ///  * @returns {string}
    ///  * @returns {number}
    ///  */
    /// function quux() { return foo; }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// /** @returns {string} */
    /// function quux() { return foo; }
    ///
    /// /** @returns {void} */
    /// function quux() {}
    /// ```
    RequireReturnsCheck,
    jsdoc,
    pedantic,
    recommended,
    config = RequireReturnsCheckConfig,
    version = "next",
    short_description =
        "Requires a return statement in the function body when a `@returns` tag is present.",
);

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

/// Tags that define a name or namepath, excluding parameters and properties.
const NAME_DEFINING_TAGS: [&str; 24] = [
    "alias",
    "callback",
    "class",
    "const",
    "constant",
    "constructor",
    "constructs",
    "enum",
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
    "template",
    "typedef",
    "var",
];

impl Rule for RequireReturnsCheck {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let func = match node.kind() {
            AstKind::Function(func)
                if func.body.is_some() || func.r#type == FunctionType::TSDeclareFunction =>
            {
                FunctionNode::Function(func)
            }
            AstKind::ArrowFunctionExpression(arrow) => FunctionNode::Arrow(arrow),
            _ => return,
        };

        let Some(jsdoc_node) = get_function_nearest_jsdoc_node(node, ctx) else {
            return;
        };
        let Some(jsdoc) = ctx.jsdoc().get_one_by_node(ctx.nodes(), jsdoc_node) else {
            return;
        };

        let settings = &ctx.settings().jsdoc;
        if should_ignore_as_internal(jsdoc, settings) || should_ignore_as_private(jsdoc, settings) {
            return;
        }

        let config = &self.0;
        let mode = settings.mode;

        if can_skip(jsdoc, node, mode, ctx) {
            return;
        }

        let is_async = func.is_async();
        if config.exempt_async && is_async {
            return;
        }

        let Some(tag_name) = preferred_returns_tag_name(jsdoc, settings, ctx) else {
            return;
        };

        let mut tags = jsdoc.tags().iter().filter(|tag| tag.kind.parsed() == tag_name);
        let Some(tag) = tags.next() else {
            return;
        };

        let jsdoc_span = jsdoc_comment_span(jsdoc);
        if tags.next().is_some() {
            ctx.diagnostic(multiple_returns_diagnostic(jsdoc_span, tag_name));
            return;
        }

        // eslint-plugin-jsdoc treats `{}` as no type, but `{ }` as a (blank) type.
        let (raw_type, has_type) = match tag.r#type() {
            Some(type_part) => (normalize_type(type_part.parsed()), type_part.raw().len() > 2),
            None => (String::new(), false),
        };
        let type_text = raw_type.trim();

        // TypeScript assertion functions: `@returns {asserts val is number}`
        if is_assertion_type(type_text) {
            return;
        }

        let return_never = type_text == "never";
        if return_never && has_value_or_executor_has_non_empty_resolve_value(func, false, false) {
            ctx.diagnostic(never_with_return_diagnostic(jsdoc_span, tag_name));
            return;
        }

        if config.no_native_types && is_async && STRICT_NATIVE_TYPES.contains(&type_text) {
            ctx.diagnostic(async_native_type_diagnostic(jsdoc_span));
            return;
        }

        let exempt_generators =
            config.exempt_generators.unwrap_or(mode == JSDocPluginMode::Typescript);

        // Check the body before the type, which may search the file for a `@typedef`.
        if !return_never
            && (!exempt_generators || !func.is_generator())
            && !has_value_or_executor_has_non_empty_resolve_value(
                func,
                config.exempt_async,
                has_type,
            )
            && (config.report_missing_return_for_undefined_types
                || !may_return_undefined(type_text, ctx))
        {
            ctx.diagnostic(missing_return_diagnostic(jsdoc_span, tag_name));
        }
    }
}

/// The full `/** ... */` span, so the diagnostic starts on the first line of
/// the block like eslint-plugin-jsdoc.
fn jsdoc_comment_span(jsdoc: &JSDoc) -> Span {
    Span::new(jsdoc.span.start.saturating_sub(3), jsdoc.span.end + 2)
}

/// Resolve the tag name used for `@returns`. Returns `None` when the tag is
/// blocked by `settings.jsdoc.tagNamePreference`, reporting it if it is used.
fn preferred_returns_tag_name<'s>(
    jsdoc: &JSDoc,
    settings: &'s JSDocPluginSettings,
    ctx: &LintContext,
) -> Option<&'s str> {
    if let Some(message) = settings.check_blocked_tag_name("returns") {
        if let Some(tag) = jsdoc.tags().iter().find(|tag| tag.kind.parsed() == "returns") {
            ctx.diagnostic(blocked_tag_diagnostic(tag.kind.span, &message));
        }
        return None;
    }

    let tag_name = settings.preferred_tag_name("returns");
    // Closure (and permissive) mode prefers `@return`.
    if tag_name == "returns"
        && matches!(settings.mode, JSDocPluginMode::Closure | JSDocPluginMode::Permissive)
        && settings.resolve_tag_name("returns") == "returns"
        && !settings.list_user_defined_tag_names().contains(&"returns")
    {
        return Some("return");
    }
    Some(tag_name)
}

/// Functions documented as abstract, constructors or interfaces need no
/// `return`.
fn can_skip(jsdoc: &JSDoc, node: &AstNode, mode: JSDocPluginMode, ctx: &LintContext) -> bool {
    let is_closure = mode == JSDocPluginMode::Closure;
    let has_voiding_tag = jsdoc.tags().iter().any(|tag| {
        let name = tag.kind.parsed();
        matches!(name, "abstract" | "virtual" | "class" | "constructor" | "interface")
            || (is_closure && name == "record")
    });
    if has_voiding_tag {
        return true;
    }

    if let AstKind::MethodDefinition(method) = ctx.nodes().parent_kind(node.id())
        && method.kind == MethodDefinitionKind::Constructor
    {
        return true;
    }

    let Some(class_node) = ctx
        .nodes()
        .ancestors(node.id())
        .find(|ancestor| matches!(ancestor.kind(), AstKind::Class(_)))
    else {
        return false;
    };
    let class_jsdoc = ctx.jsdoc().get_one_by_node(ctx.nodes(), class_node).or_else(|| {
        let parent = ctx.nodes().parent_node(class_node.id());
        match parent.kind() {
            AstKind::ExportDeclaration(_) | AstKind::ExportDefaultDeclaration(_) => {
                ctx.jsdoc().get_one_by_node(ctx.nodes(), parent)
            }
            _ => None,
        }
    });
    class_jsdoc.is_some_and(|class_jsdoc| {
        class_jsdoc.tags().iter().any(|tag| {
            let name = tag.kind.parsed();
            name == "interface" || (is_closure && name == "record")
        })
    })
}

fn is_assertion_type(type_text: &str) -> bool {
    type_text.match_indices("asserts").any(|(index, _)| {
        type_text[index + "asserts".len()..].chars().next().is_some_and(char::is_whitespace)
    })
}

/// Join a type that spans multiple lines, dropping the leading ` * ` margins.
fn normalize_type(type_text: &str) -> String {
    let mut lines = type_text.lines();
    let mut normalized = lines.next().unwrap_or_default().to_string();
    for line in lines {
        let line = line.trim_start();
        normalized.push('\n');
        normalized.push_str(line.strip_prefix('*').unwrap_or(line));
    }
    normalized
}

// Type helpers.
//
// eslint-plugin-jsdoc parses the type with `jsdoc-type-pratt-parser`, but
// only looks at the root node and, for a union, its direct members. This
// splits the type text at top-level `|` instead of parsing it.

/// Split `type_text` at top-level `|`. Returns `None` if brackets or quotes are
/// unbalanced, which eslint-plugin-jsdoc treats as a parse failure. A
/// root-level function type (`() => A | B`) is a single member.
fn split_top_level_union(type_text: &str) -> Option<Vec<&str>> {
    let mut members = vec![];
    let mut depth = 0usize;
    let mut quote = None;
    let mut start = 0;
    let mut has_arrow = false;
    let bytes = type_text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if let Some(q) = quote {
            if byte == b'\\' {
                index += 1;
            } else if byte == q {
                quote = None;
            }
            index += 1;
            continue;
        }
        match byte {
            b'\'' | b'"' | b'`' => quote = Some(byte),
            b'(' | b'[' | b'{' | b'<' => depth += 1,
            b'=' if bytes.get(index + 1) == Some(&b'>') => {
                if depth == 0 {
                    has_arrow = true;
                }
                index += 1;
            }
            b')' | b']' | b'}' | b'>' => depth = depth.checked_sub(1)?,
            b'|' if depth == 0 => {
                members.push(type_text[start..index].trim());
                start = index + 1;
            }
            _ => {}
        }
        index += 1;
    }
    if depth != 0 || quote.is_some() {
        return None;
    }
    members.push(type_text[start..].trim());
    if members.iter().any(|member| member.is_empty()) {
        return None;
    }
    if has_arrow {
        return Some(vec![type_text.trim()]);
    }
    Some(members)
}

/// Remove one pair of parentheses that wraps the whole type.
fn unwrap_parenthesis(type_text: &str) -> &str {
    let Some(inner) = type_text.strip_prefix('(').and_then(|text| text.strip_suffix(')')) else {
        return type_text;
    };
    // `(A) | (B)` starts and ends with parentheses without being wrapped.
    let mut depth = 0usize;
    for byte in inner.bytes() {
        match byte {
            b'(' => depth += 1,
            b')' => match depth.checked_sub(1) {
                Some(next) => depth = next,
                None => return type_text,
            },
            _ => {}
        }
    }
    inner.trim()
}

fn is_undefined_or_void(type_text: &str) -> bool {
    matches!(type_text, "undefined" | "void")
}

/// Port of eslint-plugin-jsdoc's `mayBeUndefinedTypeTag`.
fn may_be_undefined_type(type_text: &str) -> bool {
    let type_text = type_text.trim();
    if matches!(type_text, "undefined" | "void" | "*" | "any") {
        return true;
    }
    split_top_level_union(type_text)
        .is_some_and(|members| members.len() > 1 && members.into_iter().any(is_undefined_or_void))
}

fn is_type_name(type_text: &str) -> bool {
    let mut chars = type_text.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// Whether the `@returns` type allows the function to return nothing: the
/// root type or a top-level union member is `undefined`, `void`, or a name
/// defined in this file (e.g. by `@typedef`) whose type allows `undefined`.
fn may_return_undefined(type_text: &str, ctx: &LintContext) -> bool {
    if may_be_undefined_type(type_text) {
        return true;
    }
    if type_text.is_empty() || split_top_level_union(type_text).is_none() {
        return false;
    }

    let root = unwrap_parenthesis(type_text);
    let Some(members) = split_top_level_union(root) else {
        return false;
    };
    let candidates = if members.len() > 1 { members } else { vec![root] };

    candidates.into_iter().any(|member| {
        if is_undefined_or_void(member) {
            return true;
        }
        if !is_type_name(member) || matches!(member, "null" | "any" | "unknown" | "never") {
            return false;
        }
        find_name_defining_type(member, ctx).is_some_and(|ty| may_be_undefined_type(&ty))
    })
}

/// Find the type of the first JSDoc tag in the file that defines `name`, such
/// as `@typedef {void | Foo} name`.
fn find_name_defining_type(name: &str, ctx: &LintContext) -> Option<String> {
    let mut jsdocs = ctx.jsdoc().iter_all().collect::<Vec<_>>();
    jsdocs.sort_unstable_by_key(|jsdoc| jsdoc.span.start);
    jsdocs.into_iter().find_map(|jsdoc| {
        jsdoc.tags().iter().find_map(|tag| {
            if !NAME_DEFINING_TAGS.contains(&tag.kind.parsed()) {
                return None;
            }
            let (type_part, name_part, _) = tag.type_name_comment();
            if name_part?.parsed() != name {
                return None;
            }
            Some(type_part.map_or_else(String::new, |ty| normalize_type(ty.parsed())))
        })
    })
}

// Return value helpers, ported from eslint-plugin-jsdoc's `utils/hasReturnValue.js`.

#[derive(Clone, Copy)]
enum FunctionNode<'a, 'b> {
    Function(&'b Function<'a>),
    Arrow(&'b ArrowFunctionExpression<'a>),
}

impl<'a, 'b> FunctionNode<'a, 'b> {
    fn is_async(self) -> bool {
        match self {
            Self::Function(func) => func.r#async,
            Self::Arrow(arrow) => arrow.r#async,
        }
    }

    fn is_generator(self) -> bool {
        match self {
            Self::Function(func) => func.generator,
            Self::Arrow(_) => false,
        }
    }

    fn statements(self) -> Option<&'b [Statement<'a>]> {
        match self {
            Self::Function(func) => func.body.as_ref().map(|body| body.statements.as_slice()),
            Self::Arrow(arrow) => {
                if arrow.get_expression().is_some() {
                    None
                } else {
                    arrow.body.as_function_body().map(|body| body.statements.as_slice())
                }
            }
        }
    }
}

/// A `return;` found while a valueless return should fail the whole check.
struct NullReturn;

type PromiseFilter<'f> = &'f dyn Fn(&NewExpression) -> bool;

fn is_new_promise<'b, 'a>(expr: &'b Expression<'a>) -> Option<&'b NewExpression<'a>> {
    match expr.without_parentheses() {
        Expression::NewExpression(new_expr) if new_expr.callee.is_specific_id("Promise") => {
            Some(new_expr)
        }
        _ => None,
    }
}

fn is_void_promise(new_expr: &NewExpression) -> bool {
    new_expr
        .type_arguments
        .as_ref()
        .and_then(|args| args.params.first())
        .is_some_and(|ty| matches!(ty, TSType::TSVoidKeyword(_)))
}

/// The declared return type of a bodyless function is not `never`,
/// `undefined` or `void`.
fn declared_return_type_has_value(func: &Function) -> bool {
    func.return_type.as_ref().is_some_and(|annotation| {
        !matches!(
            annotation.type_annotation,
            TSType::TSNeverKeyword(_) | TSType::TSUndefinedKeyword(_) | TSType::TSVoidKeyword(_)
        )
    })
}

fn arrow_expression_has_value(expr: &Expression) -> bool {
    is_new_promise(expr).is_none_or(|new_expr| !is_void_promise(new_expr))
}

fn function_has_return_value(
    func: FunctionNode,
    throw_on_null_return: bool,
    filter: Option<PromiseFilter>,
) -> Result<bool, NullReturn> {
    match func {
        FunctionNode::Arrow(arrow) => {
            if let Some(expr) = arrow.get_expression() {
                return Ok(arrow_expression_has_value(expr));
            }
        }
        FunctionNode::Function(func) if func.body.is_none() => {
            return Ok(declared_return_type_has_value(func));
        }
        FunctionNode::Function(_) => {}
    }
    statements_have_return_value(
        func.statements().unwrap_or_default(),
        throw_on_null_return,
        filter,
    )
}

fn statements_have_return_value(
    statements: &[Statement],
    throw_on_null_return: bool,
    filter: Option<PromiseFilter>,
) -> Result<bool, NullReturn> {
    for statement in statements {
        if let Statement::FunctionDeclaration(func) = statement
            && func.r#type == FunctionType::FunctionDeclaration
        {
            continue;
        }
        if has_return_value(statement, throw_on_null_return, filter)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn has_return_value(
    statement: &Statement,
    throw_on_null_return: bool,
    filter: Option<PromiseFilter>,
) -> Result<bool, NullReturn> {
    match statement {
        Statement::FunctionDeclaration(func) => {
            function_has_return_value(FunctionNode::Function(func), throw_on_null_return, filter)
        }
        Statement::BlockStatement(block) => {
            statements_have_return_value(&block.body, throw_on_null_return, filter)
        }
        Statement::DoWhileStatement(stmt) => {
            has_return_value(&stmt.body, throw_on_null_return, filter)
        }
        Statement::ForInStatement(stmt) => {
            has_return_value(&stmt.body, throw_on_null_return, filter)
        }
        Statement::ForOfStatement(stmt) => {
            has_return_value(&stmt.body, throw_on_null_return, filter)
        }
        Statement::ForStatement(stmt) => has_return_value(&stmt.body, throw_on_null_return, filter),
        Statement::LabeledStatement(stmt) => {
            has_return_value(&stmt.body, throw_on_null_return, filter)
        }
        Statement::WhileStatement(stmt) => {
            has_return_value(&stmt.body, throw_on_null_return, filter)
        }
        Statement::WithStatement(stmt) => {
            has_return_value(&stmt.body, throw_on_null_return, filter)
        }
        Statement::IfStatement(stmt) => {
            if has_return_value(&stmt.consequent, throw_on_null_return, filter)? {
                return Ok(true);
            }
            match &stmt.alternate {
                Some(alternate) => has_return_value(alternate, throw_on_null_return, filter),
                None => Ok(false),
            }
        }
        Statement::ReturnStatement(stmt) => {
            let Some(argument) = &stmt.argument else {
                return if throw_on_null_return { Err(NullReturn) } else { Ok(false) };
            };
            if let Some(filter) = filter
                && let Some(new_expr) = is_new_promise(argument)
            {
                return Ok(filter(new_expr));
            }
            Ok(true)
        }
        Statement::SwitchStatement(stmt) => {
            for case in &stmt.cases {
                for consequent in &case.consequent {
                    if has_return_value(consequent, throw_on_null_return, filter)? {
                        return Ok(true);
                    }
                }
            }
            Ok(false)
        }
        Statement::TryStatement(stmt) => {
            if statements_have_return_value(&stmt.block.body, throw_on_null_return, filter)? {
                return Ok(true);
            }
            if let Some(handler) = &stmt.handler
                && statements_have_return_value(&handler.body.body, throw_on_null_return, filter)?
            {
                return Ok(true);
            }
            match &stmt.finalizer {
                Some(finalizer) => {
                    statements_have_return_value(&finalizer.body, throw_on_null_return, filter)
                }
                None => Ok(false),
            }
        }
        _ => Ok(false),
    }
}

fn has_return_value_lenient(statement: &Statement, filter: Option<PromiseFilter>) -> bool {
    has_return_value(statement, false, filter).unwrap_or(false)
}

fn function_all_branches_have_return_values(func: FunctionNode, filter: PromiseFilter) -> bool {
    match func {
        FunctionNode::Arrow(arrow) => {
            if let Some(expr) = arrow.get_expression() {
                return arrow_expression_has_value(expr);
            }
        }
        FunctionNode::Function(func) if func.body.is_none() => {
            return declared_return_type_has_value(func);
        }
        FunctionNode::Function(_) => {}
    }
    let statements = func.statements().unwrap_or_default();
    statements.last().is_some_and(|last| all_branches_have_return_values(last, filter))
        || statements.iter().any(|statement| matches!(statement, Statement::ReturnStatement(_)))
}

fn block_all_branches_have_return_values(statements: &[Statement], filter: PromiseFilter) -> bool {
    statements.last().is_some_and(|last| all_branches_have_return_values(last, filter))
}

fn is_true_literal(expr: &Expression) -> bool {
    matches!(expr.without_parentheses(), Expression::BooleanLiteral(lit) if lit.value)
}

fn all_branches_have_return_values(statement: &Statement, filter: PromiseFilter) -> bool {
    match statement {
        Statement::FunctionDeclaration(func) => {
            function_all_branches_have_return_values(FunctionNode::Function(func), filter)
        }
        Statement::BlockStatement(block) => {
            block_all_branches_have_return_values(&block.body, filter)
        }
        // An infinite loop only needs one branch to return.
        Statement::DoWhileStatement(stmt) if is_true_literal(&stmt.test) => {
            has_return_value_lenient(&stmt.body, Some(filter))
        }
        Statement::WhileStatement(stmt) if is_true_literal(&stmt.test) => {
            has_return_value_lenient(&stmt.body, Some(filter))
        }
        Statement::ForStatement(stmt) if stmt.test.is_none() => {
            has_return_value_lenient(&stmt.body, Some(filter))
        }
        Statement::DoWhileStatement(stmt) => all_branches_have_return_values(&stmt.body, filter),
        Statement::WhileStatement(stmt) => all_branches_have_return_values(&stmt.body, filter),
        Statement::ForStatement(stmt) => all_branches_have_return_values(&stmt.body, filter),
        Statement::ForInStatement(stmt) => all_branches_have_return_values(&stmt.body, filter),
        Statement::ForOfStatement(stmt) => all_branches_have_return_values(&stmt.body, filter),
        Statement::LabeledStatement(stmt) => all_branches_have_return_values(&stmt.body, filter),
        Statement::WithStatement(stmt) => all_branches_have_return_values(&stmt.body, filter),
        Statement::IfStatement(stmt) => {
            all_branches_have_return_values(&stmt.consequent, filter)
                && stmt
                    .alternate
                    .as_ref()
                    .is_some_and(|alternate| all_branches_have_return_values(alternate, filter))
        }
        Statement::ReturnStatement(stmt) => {
            let Some(argument) = &stmt.argument else {
                return false;
            };
            if let Some(new_expr) = is_new_promise(argument) {
                return filter(new_expr);
            }
            true
        }
        Statement::SwitchStatement(stmt) => stmt.cases.iter().all(|case| {
            !case.consequent.iter().any(|consequent| match consequent {
                Statement::BreakStatement(_) => true,
                Statement::ReturnStatement(ret) => ret.argument.is_none(),
                _ => false,
            })
        }),
        Statement::ThrowStatement(_) => true,
        Statement::TryStatement(stmt) => {
            // If `finally` returns, all branches return.
            if let Some(finalizer) = &stmt.finalizer
                && block_all_branches_have_return_values(&finalizer.body, filter)
            {
                return true;
            }
            // A return in `try`/`catch` may still happen despite `finally`.
            block_all_branches_have_return_values(&stmt.block.body, filter)
                && stmt.handler.as_ref().is_none_or(|handler| {
                    block_all_branches_have_return_values(&handler.body.body, filter)
                })
                && stmt.finalizer.as_ref().is_none_or(|finalizer| {
                    statements_have_return_value(&finalizer.body, true, Some(filter)).is_ok()
                })
        }
        _ => false,
    }
}

/// Port of eslint-plugin-jsdoc's `hasValueOrExecutorHasNonEmptyResolveValue`.
fn has_value_or_executor_has_non_empty_resolve_value(
    func: FunctionNode,
    any_promise_as_return: bool,
    all_branches: bool,
) -> bool {
    let filter = |new_expr: &NewExpression| -> bool {
        if any_promise_as_return {
            return true;
        }
        if is_void_promise(new_expr) {
            return false;
        }
        let Some(executor) = new_expr.arguments.first() else {
            return false;
        };
        let (first_param, body) = match executor {
            Argument::FunctionExpression(func) => {
                let Some(body) = &func.body else {
                    return false;
                };
                let Some(first_param) = func.params.items.first() else {
                    return false;
                };
                (first_param, ResolverScope::Statements(&body.statements))
            }
            Argument::ArrowFunctionExpression(arrow) => {
                let Some(first_param) = arrow.params.items.first() else {
                    return false;
                };
                let body = match arrow.get_expression() {
                    Some(expr) => ResolverScope::Expression(expr),
                    None => ResolverScope::Statements(
                        arrow
                            .body
                            .as_function_body()
                            .map_or(&[], |body| body.statements.as_slice()),
                    ),
                };
                (first_param, body)
            }
            _ => return false,
        };
        let resolver_name = match &first_param.pattern {
            BindingPattern::BindingIdentifier(ident) => Some(ident.name.as_str()),
            _ => None,
        };
        let resolver = Resolver { name: resolver_name };
        match body {
            ResolverScope::Statements(statements) => resolver.in_statements(statements),
            ResolverScope::Expression(expr) => resolver.in_expression(expr),
        }
    };

    if all_branches {
        match function_has_return_value(func, true, Some(&filter)) {
            Ok(true) => function_all_branches_have_return_values(func, &filter),
            Ok(false) | Err(NullReturn) => false,
        }
    } else {
        function_has_return_value(func, false, Some(&filter)).unwrap_or(false)
    }
}

enum ResolverScope<'a, 'b> {
    Statements(&'b [Statement<'a>]),
    Expression(&'b Expression<'a>),
}

/// Port of eslint-plugin-jsdoc's `hasNonEmptyResolverCall`: whether the
/// Promise executor calls its resolver with an argument, or passes it to
/// another function.
struct Resolver<'n> {
    /// eslint-plugin-jsdoc compares names, so a non-identifier resolver has no name.
    name: Option<&'n str>,
}

impl Resolver<'_> {
    fn in_statements(&self, statements: &[Statement]) -> bool {
        statements.iter().any(|statement| self.in_statement(statement))
    }

    fn shadows(&self, first_param: Option<&BindingPattern>) -> bool {
        let first_name = first_param.and_then(|pattern| match pattern {
            BindingPattern::BindingIdentifier(ident) => Some(ident.name.as_str()),
            _ => None,
        });
        first_name == self.name
    }

    fn in_function(&self, func: &Function) -> bool {
        if self.shadows(func.params.items.first().map(|param| &param.pattern)) {
            return false;
        }
        func.body.as_ref().is_some_and(|body| self.in_statements(&body.statements))
    }

    fn in_arrow(&self, arrow: &ArrowFunctionExpression) -> bool {
        if self.shadows(arrow.params.items.first().map(|param| &param.pattern)) {
            return false;
        }
        match arrow.get_expression() {
            Some(expr) => self.in_expression(expr),
            None => arrow
                .body
                .as_function_body()
                .is_some_and(|body| self.in_statements(&body.statements)),
        }
    }

    fn in_class_elements(&self, elements: &[ClassElement]) -> bool {
        elements.iter().any(|element| match element {
            ClassElement::MethodDefinition(method) => {
                method.decorators.iter().any(|decorator| self.in_expression(&decorator.expression))
                    || self.in_property_key(&method.key)
                    || self.in_function(&method.value)
            }
            ClassElement::PropertyDefinition(prop) => {
                self.in_property_key(&prop.key)
                    || prop.value.as_ref().is_some_and(|value| self.in_expression(value))
            }
            _ => false,
        })
    }

    fn in_property_key(&self, key: &PropertyKey) -> bool {
        key.as_expression().is_some_and(|expr| self.in_expression(expr))
    }

    fn in_binding_pattern(&self, pattern: &BindingPattern) -> bool {
        match pattern {
            BindingPattern::BindingIdentifier(_) => false,
            BindingPattern::AssignmentPattern(pattern) => self.in_expression(&pattern.right),
            BindingPattern::ArrayPattern(pattern) => pattern
                .elements
                .iter()
                .filter_map(|element| element.as_binding_pattern())
                .any(|element| self.in_binding_pattern(element)),
            BindingPattern::ObjectPattern(pattern) => pattern.properties.iter().any(|prop| {
                self.in_property_key(&prop.key) || self.in_binding_pattern(&prop.value)
            }),
        }
    }

    fn in_statement(&self, statement: &Statement) -> bool {
        match statement {
            Statement::BlockStatement(block) => self.in_statements(&block.body),
            Statement::ExpressionStatement(stmt) => self.in_expression(&stmt.expression),
            Statement::FunctionDeclaration(func) => self.in_function(func),
            Statement::ClassDeclaration(class) => self.in_class_elements(&class.body.body),
            Statement::IfStatement(stmt) => {
                self.in_expression(&stmt.test)
                    || self.in_statement(&stmt.consequent)
                    || stmt.alternate.as_ref().is_some_and(|alternate| self.in_statement(alternate))
            }
            Statement::DoWhileStatement(stmt) => self.in_statement(&stmt.body),
            Statement::ForInStatement(stmt) => self.in_statement(&stmt.body),
            Statement::ForOfStatement(stmt) => self.in_statement(&stmt.body),
            Statement::ForStatement(stmt) => self.in_statement(&stmt.body),
            Statement::LabeledStatement(stmt) => self.in_statement(&stmt.body),
            Statement::WhileStatement(stmt) => self.in_statement(&stmt.body),
            Statement::WithStatement(stmt) => self.in_statement(&stmt.body),
            Statement::ReturnStatement(stmt) => {
                stmt.argument.as_ref().is_some_and(|argument| self.in_expression(argument))
            }
            Statement::SwitchStatement(stmt) => stmt
                .cases
                .iter()
                .any(|case| case.consequent.iter().any(|stmt| self.in_statement(stmt))),
            Statement::TryStatement(stmt) => {
                self.in_statements(&stmt.block.body)
                    || stmt
                        .handler
                        .as_ref()
                        .is_some_and(|handler| self.in_statements(&handler.body.body))
                    || stmt
                        .finalizer
                        .as_ref()
                        .is_some_and(|finalizer| self.in_statements(&finalizer.body))
            }
            Statement::VariableDeclaration(decl) => decl.declarations.iter().any(|declarator| {
                self.in_binding_pattern(&declarator.id)
                    || declarator.init.as_ref().is_some_and(|init| self.in_expression(init))
            }),
            _ => false,
        }
    }

    fn in_argument(&self, argument: &Argument) -> bool {
        match argument {
            Argument::SpreadElement(spread) => self.in_expression(&spread.argument),
            _ => argument.as_expression().is_some_and(|expr| {
                matches!(expr, Expression::Identifier(ident) if Some(ident.name.as_str()) == self.name)
                    || self.in_expression(expr)
            }),
        }
    }

    fn in_call(&self, callee: &Expression, arguments: &[Argument]) -> bool {
        let callee_name = match callee {
            Expression::Identifier(ident) => Some(ident.name.as_str()),
            _ => None,
        };
        (callee_name == self.name && !arguments.is_empty())
            || arguments.iter().any(|argument| self.in_argument(argument))
    }

    fn in_assignment_target(&self, target: &AssignmentTarget) -> bool {
        match target {
            AssignmentTarget::ComputedMemberExpression(member) => {
                self.in_expression(&member.object) || self.in_expression(&member.expression)
            }
            AssignmentTarget::StaticMemberExpression(member) => self.in_expression(&member.object),
            AssignmentTarget::PrivateFieldExpression(member) => self.in_expression(&member.object),
            _ => false,
        }
    }

    fn in_expression(&self, expr: &Expression) -> bool {
        match expr {
            Expression::ParenthesizedExpression(paren) => self.in_expression(&paren.expression),
            Expression::ArrayExpression(array) => {
                array.elements.iter().any(|element| match element {
                    ArrayExpressionElement::SpreadElement(spread) => {
                        self.in_expression(&spread.argument)
                    }
                    ArrayExpressionElement::Elision(_) => false,
                    _ => element.as_expression().is_some_and(|expr| self.in_expression(expr)),
                })
            }
            Expression::ArrowFunctionExpression(arrow) => self.in_arrow(arrow),
            Expression::FunctionExpression(func) => self.in_function(func),
            Expression::AssignmentExpression(assign) => {
                self.in_assignment_target(&assign.left) || self.in_expression(&assign.right)
            }
            Expression::BinaryExpression(binary) => {
                self.in_expression(&binary.left) || self.in_expression(&binary.right)
            }
            Expression::LogicalExpression(logical) => {
                self.in_expression(&logical.left) || self.in_expression(&logical.right)
            }
            Expression::AwaitExpression(expr) => self.in_expression(&expr.argument),
            Expression::UnaryExpression(expr) => self.in_expression(&expr.argument),
            Expression::YieldExpression(expr) => {
                expr.argument.as_ref().is_some_and(|argument| self.in_expression(argument))
            }
            Expression::CallExpression(call) => self.in_call(&call.callee, &call.arguments),
            Expression::ChainExpression(chain) => match &chain.expression {
                ChainElement::CallExpression(call) => self.in_call(&call.callee, &call.arguments),
                ChainElement::ComputedMemberExpression(member) => {
                    self.in_expression(&member.object) || self.in_expression(&member.expression)
                }
                ChainElement::StaticMemberExpression(member) => self.in_expression(&member.object),
                ChainElement::PrivateFieldExpression(member) => self.in_expression(&member.object),
                ChainElement::TSNonNullExpression(expr) => self.in_expression(&expr.expression),
            },
            Expression::ClassExpression(class) => self.in_class_elements(&class.body.body),
            Expression::ConditionalExpression(cond) => {
                self.in_expression(&cond.test)
                    || self.in_expression(&cond.consequent)
                    || self.in_expression(&cond.alternate)
            }
            Expression::ImportExpression(import) => self.in_expression(&import.source),
            Expression::ComputedMemberExpression(member) => {
                self.in_expression(&member.object) || self.in_expression(&member.expression)
            }
            Expression::StaticMemberExpression(member) => self.in_expression(&member.object),
            Expression::PrivateFieldExpression(member) => self.in_expression(&member.object),
            Expression::ObjectExpression(object) => {
                object.properties.iter().any(|prop| match prop {
                    ObjectPropertyKind::ObjectProperty(prop) => {
                        self.in_property_key(&prop.key) || self.in_expression(&prop.value)
                    }
                    ObjectPropertyKind::MethodProperty(method) => {
                        self.in_property_key(&method.key) || self.in_function(&method.value)
                    }
                    ObjectPropertyKind::SpreadProperty(spread) => {
                        self.in_expression(&spread.argument)
                    }
                })
            }
            Expression::SequenceExpression(seq) => {
                seq.expressions.iter().any(|expr| self.in_expression(expr))
            }
            Expression::TemplateLiteral(template) => {
                template.expressions.iter().any(|expr| self.in_expression(expr))
            }
            Expression::TaggedTemplateExpression(tagged) => {
                tagged.quasi.expressions.iter().any(|expr| self.in_expression(expr))
            }
            _ => false,
        }
    }
}

#[test]
fn test() {
    use std::path::PathBuf;

    use crate::tester::Tester;

    let pass = vec![
        (
            r"
          /**
           * @returns Foo.
           */
          function quux () {

            return foo;
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {string} Foo.
           */
          function quux () {

            return foo;
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {SomeType} Foo.
           */
          const quux = () => foo;
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {undefined} Foo.
           */
          function quux () {}
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns { void } Foo.
           */
          function quux () {}
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {Promise<void>}
           */
          async function quux() {}
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {Promise<void>}
           */
          const quux = async function () {}
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {Promise<void>}
           */
          const quux = async () => {}
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns Foo.
           * @abstract
           */
          function quux () {
            throw new Error('must be implemented by subclass!');
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns Foo.
           * @virtual
           */
          function quux () {
            throw new Error('must be implemented by subclass!');
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns Foo.
           * @constructor
           */
          function quux () {
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"mode": "closure"}}})),
            None,
        ),
        (
            r"
          /**
           * @returns {undefined} Foo.
           */
          function quux () {
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {void} Foo.
           */
          function quux () {
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {void} Foo.
           */
          function quux () {
            return undefined;
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {never} Foo.
           */
          function quux () {
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {void} Foo.
           */
          function quux () {
            return;
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return undefined;
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           *
           */
          function quux () {
            return;
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            for (const i of abc) {
              return true;
            }
            return true;
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            for (const a in b) {
              return true;
            }
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            for (const a of b) {
              return true;
            }
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            loop: for (const a of b) {
              return true;
            }
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            for (let i=0; i<n; i+=1) {
              return true;
            }
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            while(true) {
              return true
            }
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            do {
              return true
            }
            while(true)
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            if (true) {
              return true;
            }
            return true;
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            var a = {};
            with (a) {
              return true;
            }
          }
      ",
            None,
            None,
            Some(PathBuf::from("require_returns_check.cjs")),
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {Promise<number>}
           */
          async function quux() {
            return 5;
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {Promise<number>}
           */
          async function quux() {
            return 5;
          }
      ",
            Some(serde_json::json!([{"exemptAsync": false}])),
            None,
            None,
        ),
        (
            r"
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
      ",
            Some(serde_json::json!([{"exemptAsync": false}])),
            None,
            None,
        ),
        (
            r"
        /**
         * Description.
         * @returns {void}
         */
        async function foo() {
          return new Promise(resolve => resolve());
        }
      ",
            Some(serde_json::json!([{"reportMissingReturnForUndefinedTypes": true}])),
            None,
            None,
        ),
        (
            r"
          /**
           * @returns { void } Foo.
           */
          function quux () {
            return undefined;
          }
      ",
            Some(serde_json::json!([{"reportMissingReturnForUndefinedTypes": true}])),
            None,
            None,
        ),
        (
            r"
          /**
           * @returns { string } Foo.
           */
          function quux () {
            return 'abc';
          }
      ",
            Some(serde_json::json!([{"reportMissingReturnForUndefinedTypes": true}])),
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {IterableIterator<any>}
           */
          function * quux() {}
      ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"mode": "typescript"}}})),
            None,
        ),
        (
            r"
          /**
           * @returns {IterableIterator<any>}
           */
          function * quux() {}
      ",
            Some(serde_json::json!([{"exemptGenerators": true}])),
            Some(serde_json::json!({"settings": {"jsdoc": {"mode": "jsdoc"}}})),
            None,
        ),
        (
            r"
      /**
       * @param {unknown} val
       * @returns { asserts val is number }
       */
      function assertNumber(val) {
        assert(typeof val === 'number');
      }
      ",
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * Reads a test fixture.
       *
       * @param path The path to resolve relative to the fixture base. It will be normalized for the
       * operating system.
       *
       * @returns The file contents as buffer.
       */
      export function readFixture(path: string): Promise<Buffer>;
      ",
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * Reads a test fixture.
       *
       * @param path The path to resolve relative to the fixture base. It will be normalized for the
       * operating system.
       *
       * @returns {SomeType} The file contents as buffer.
       */
      export function readFixture(path: string): Promise<Buffer>;
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * Reads a test fixture.
       *
       * @param path The path to resolve relative to the fixture base. It will be normalized for the
       * operating system.
       *
       * @returns {void} The file contents as buffer.
       */
      export function readFixture(path: string);
      ",
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * @returns {SomeType}
       */
      function quux (path) {
        if (true) {
          return 5;
        }
        return 15;
      };
      ",
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * @returns {SomeType} Foo.
       */
      const quux = () => new Promise((resolve) => {
        resolve(3);
      });
      ",
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * @returns {SomeType} Foo.
       */
      const quux = function () {
        return new Promise((resolve) => {
          resolve(3);
        });
      };
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            if (true) {
              return true;
            }

            throw new Error('Fail');
          }
      ",
            None,
            None,
            None,
        ),
        (
            r#"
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
      "#,
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * Maybe return a boolean.
       * @returns {boolean|void} true, or undefined.
       */
      function maybeTrue() {
        if (Math.random() > 0.5) {
          return true;
        }
      }
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * Maybe return a boolean.
       * @return {boolean|void} true, or undefined.
       */
      function maybeTrue() {
        if (Math.random() > 0.5) {
          return true;
        }
      }
      ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"mode": "permissive"}}})),
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"mode": "permissive"}}})),
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
      const f =
        /**
         * Description.
         *
         * @returns Result.
         */
        () => {
          return function () {};
        };
      ",
            None,
            None,
            None,
        ),
        (
            r#"
      /**
       * Description.
       *
       * @returns Result.
       */
      export function f(): string {
        return "";

        interface I {}
      }
      "#,
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * @param {boolean} bar A fun variable.
       * @returns {*} Anything at all!
       */
      function foo( bar ) {
        if ( bar ) {
          return functionWithUnknownReturnType();
        }
      }
      ",
            None,
            None,
            None,
        ),
        (
            r#"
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
      "#,
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * @returns
       */
      const quux = (someVar) => {
        if (someVar) {
          return true;
        }
      };
  ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        // Additional cases, checked against eslint-plugin-jsdoc 65.0.1.
        (
            r"/**
 * @constant {void|string} MaybeResult
 */
/**
 * @returns {MaybeResult}
 */
function quux () {}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @typedef {void|string} MaybeResult
 */
/**
 * @returns {number|MaybeResult}
 */
function quux () {}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @returns {null|undefined}
 */
function quux () {}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @returns {}
 */
function quux () { if (a) { return 1; } }
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @returns {string}
 */
function quux () {}
",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"mode": "closure"}}})),
            None,
        ),
        (
            r"/**
 * @returns {Iterator}
 */
function * quux () {}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @returns {Promise<string>}
 */
function quux () { return new Promise((resolve) => { foo(resolve); }); }
",
            Some(serde_json::json!([{"exemptAsync": false}])),
            None,
            None,
        ),
        (
            r"/**
 * @interface
 */
export class Foo {
  /**
   * @returns {string}
   */
  bar () {}
}
",
            None,
            None,
            None,
        ),
        (
            r"class Foo {
  /**
   * @returns {Foo}
   */
  constructor () {}
}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @private
 * @returns {string}
 */
function quux () {}
",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"ignorePrivate": true}}})),
            None,
        ),
    ];

    let fail = vec![
        (
            r"
          /**
           * @returns
           */
          function quux (foo) {

          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @return
           */
          function quux (foo) {

          }
      ",
            None,
            Some(
                serde_json::json!({"settings": {"jsdoc": {"tagNamePreference": {"returns": "return"}}}}),
            ),
            None,
        ),
        (
            r"
            /**
             * @returns
             */
            const quux = () => {}
        ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {undefined} Foo.
           * @returns {String} Foo.
           */
          function quux () {

            return foo;
          }
        ",
            None,
            None,
            None,
        ),
        (
            r"
      const language = {
        /**
         * @param {string} name
         * @returns {string}
         */
        get name() {
          this._name = name;
        }
      }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          class Foo {
            /**
             * @returns {string}
             */
            bar () {
            }
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns
           */
          function quux () {

          }
      ",
            None,
            Some(
                serde_json::json!({"settings": {"jsdoc": {"tagNamePreference": {"returns": false}}}}),
            ),
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {Promise<void>}
           */
          async function quux() {}
      ",
            Some(serde_json::json!([{"exemptAsync": false}])),
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {IterableIterator<any>}
           */
          function * quux() {}
      ",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"mode": "jsdoc"}}})),
            None,
        ),
        (
            r"
          /**
           * @returns {IterableIterator<any>}
           */
          function * quux() {}
      ",
            Some(serde_json::json!([{"exemptGenerators": false}])),
            Some(serde_json::json!({"settings": {"jsdoc": {"mode": "typescript"}}})),
            None,
        ),
        (
            r"
          /**
           * @returns {Promise<void>}
           */
          function quux() {
            return new Promise((resolve, reject) => {})
          }
      ",
            Some(serde_json::json!([{"exemptAsync": false}])),
            None,
            None,
        ),
        (
            r"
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
      ",
            Some(serde_json::json!([{"exemptAsync": false}])),
            None,
            None,
        ),
        (
            r"
        /**
         * Description.
         * @returns {SomeType}
         */
        async function foo() {
          return new Promise(resolve => resolve());
        }
      ",
            Some(serde_json::json!([{"exemptAsync": false}])),
            None,
            None,
        ),
        (
            r"
        /**
         * Description.
         * @returns {void}
         */
        async function foo() {
          return new Promise(resolve => resolve());
        }
      ",
            Some(
                serde_json::json!([{"exemptAsync": false, "reportMissingReturnForUndefinedTypes": true}]),
            ),
            None,
            None,
        ),
        (
            r"
          /**
           * @returns { void } Foo.
           */
          function quux () {}
      ",
            Some(serde_json::json!([{"reportMissingReturnForUndefinedTypes": true}])),
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {never} Foo.
           */
          function quux () {
            return undefined;
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {never}
           */
          function quux (foo) {
            return foo;
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * Reads a test fixture.
       *
       * @param path The path to resolve relative to the fixture base. It will be normalized for the
       * operating system.
       *
       * @returns The file contents as buffer.
       */
      export function readFixture(path: string): void;
      ",
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * Reads a test fixture.
       *
       * @param path The path to resolve relative to the fixture base. It will be normalized for the
       * operating system.
       *
       * @returns The file contents as buffer.
       */
      export function readFixture(path: string);
      ",
            None,
            None,
            None,
        ),
        (
            r"
      /**
       * @returns {SomeType}
       */
      function quux (path) {
        if (true) {
          return;
        }
        return 15;
      };
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            if (true) {
              return true;
            }
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            if (true) {
            } else {
              return;
            }
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {boolean}
           */
          const quux = (someVar) => {
            if (someVar) {
              return true;
            }
          };
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            try {
              return true;
            } catch (error) {
            }
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            if (true) {
              throw new Error('abc');
            }

            throw new Error('def');
          }
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {true}
           */
          function quux () {
            if (true) {
              return true;
            }

            const a = () => {};
          }
      ",
            None,
            None,
            None,
        ),
        (
            r#"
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
      "#,
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
          /**
           * @returns {number}
           */
          async function quux (foo) {

          }
      ",
            Some(serde_json::json!([{"exemptAsync": false}])),
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        (
            r"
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
      ",
            None,
            None,
            None,
        ),
        // Additional cases, checked against eslint-plugin-jsdoc 65.0.1.
        (
            r"/**
 * @returns {() => string | void}
 */
function quux () {}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @returns {((string|void))}
 */
function quux () {}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @returns {(void|string)|number}
 */
function quux () {}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @returns {'a|void'}
 */
function quux () {}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @returns {string|void>}
 */
function quux () {}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @callback MaybeResult
 */
/**
 * @returns {MaybeResult}
 */
function quux () {}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @typedef {(void|string)} MaybeResult
 */
/**
 * @returns {MaybeResult}
 */
function quux () {}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @returns {*|string}
 */
function quux () {}
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @returns { }
 */
function quux () { if (a) { return 1; } }
",
            None,
            None,
            None,
        ),
        (
            r"/**
 * @return {string}
 */
function quux () {}
",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"mode": "closure"}}})),
            None,
        ),
        (
            r"/**
 * @return {Iterator}
 */
function * quux () {}
",
            None,
            Some(serde_json::json!({"settings": {"jsdoc": {"mode": "closure"}}})),
            None,
        ),
        (
            r"/**
 * @returns {string}
 */
function quux () {}
",
            None,
            Some(
                serde_json::json!({"settings": {"jsdoc": {"tagNamePreference": {"returns": {"message": "Use something else"}}}}}),
            ),
            None,
        ),
        (
            r"/**
 * @returns {Promise<string>}
 */
function quux () { return new Promise((resolve) => { [1].forEach((resolve) => resolve(1)); }); }
",
            Some(serde_json::json!([{"exemptAsync": false}])),
            None,
            None,
        ),
        (
            r"const o = {
  /**
   * @returns {string}
   */
  bar () {}
};
",
            None,
            None,
            None,
        ),
    ];

    Tester::new(RequireReturnsCheck::NAME, RequireReturnsCheck::PLUGIN, pass, fail)
        .test_and_snapshot();
}
