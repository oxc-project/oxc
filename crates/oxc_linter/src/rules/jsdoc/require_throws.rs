use oxc_ast::{
    AstKind,
    ast::{FunctionType, Statement},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::JSDoc;
use oxc_span::{GetSpan, Span};
use oxc_syntax::line_terminator::LineTerminatorSplitter;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::{
    AstNode,
    config::JSDocPluginSettings,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

#[derive(Debug, Default, Clone, Deserialize)]
pub struct RequireThrows(Box<RequireThrowsConfig>);

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct RequireThrowsConfig {
    /// Select function nodes by exact kind, as a string or an object with a `context` property.
    /// Defaults to all three function kinds. General AST and comment selectors are unsupported.
    contexts: Option<Vec<ThrowsContext>>,
    /// Tags that exempt the function from documenting throws.
    exempted_by: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
enum ThrowsContext {
    Kind(FunctionContext),
    Selector { context: FunctionContext },
}

impl ThrowsContext {
    fn kind(&self) -> FunctionContext {
        match self {
            Self::Kind(kind) | Self::Selector { context: kind } => *kind,
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema, PartialEq, Eq)]
enum FunctionContext {
    ArrowFunctionExpression,
    FunctionDeclaration,
    FunctionExpression,
}

impl Default for RequireThrowsConfig {
    fn default() -> Self {
        Self { contexts: None, exempted_by: vec!["inheritDoc".into(), "inheritdoc".into()] }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires a `@throws` tag on documented synchronous functions that throw, and
    /// reports a `@throws {never}` tag when the function throws.
    ///
    /// The `contexts` option supports the exact node kinds `FunctionDeclaration`,
    /// `FunctionExpression` and `ArrowFunctionExpression`. Each entry can also be
    /// an object such as `{ "context": "FunctionDeclaration" }`. Complex selectors,
    /// comment filters, and the upstream `any` context are unsupported.
    ///
    /// ### Why is this bad?
    ///
    /// Callers need to know when a function can throw an exception.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /** Reads a value. */
    /// function read(value) {
    ///   if (!value) throw new Error("Missing value");
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /** @throws {Error} If the value is missing. */
    /// function read(value) {
    ///   if (!value) throw new Error("Missing value");
    /// }
    /// ```
    RequireThrows,
    jsdoc,
    pedantic,
    config = RequireThrowsConfig,
    version = "next",
    short_description = "Require JSDoc `@throws` tags for functions that throw.",
);

impl Rule for RequireThrows {
    fn from_configuration(value: Value) -> Result<Self, serde_json::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let (context, body, is_async) = match node.kind() {
            AstKind::Function(function) => {
                let context = match function.r#type {
                    FunctionType::FunctionDeclaration => FunctionContext::FunctionDeclaration,
                    FunctionType::FunctionExpression => FunctionContext::FunctionExpression,
                    _ => return,
                };
                (context, function.body.as_deref(), function.r#async)
            }
            AstKind::ArrowFunctionExpression(arrow) => {
                (FunctionContext::ArrowFunctionExpression, arrow.get_function_body(), arrow.r#async)
            }
            _ => return,
        };

        if self
            .0
            .contexts
            .as_ref()
            .is_some_and(|filters| !filters.iter().any(|filter| filter.kind() == context))
        {
            return;
        }
        let Some(doc) = associated_doc(node, ctx) else { return };
        let settings = &ctx.settings().jsdoc;
        if should_ignore_as_private(&doc, settings)
            || should_ignore_as_internal(&doc, settings)
            || doc.tags().iter().any(|tag| {
                let name = tag.kind.parsed();
                ["abstract", "virtual", "type"].iter().any(|s| name.eq_ignore_ascii_case(s))
                    || self.0.exempted_by.iter().any(|s| name == s)
            })
            || replaces_docs(&doc, settings)
        {
            return;
        }

        if let Some(class) =
            ctx.nodes().ancestors(node.id()).find(|n| matches!(n.kind(), AstKind::Class(_)))
            && let Some(class_doc) = associated_doc(class, ctx)
            && replaces_docs(&class_doc, settings)
        {
            return;
        }

        if let Some(reason) = settings.blocked_tag_message("throws", "Unexpected tag `@throws`") {
            if let Some(tag) = doc.tags().iter().find(|tag| tag.kind.parsed() == "throws") {
                ctx.diagnostic(OxcDiagnostic::warn(reason.to_owned()).with_label(tag.kind.span));
            }
            return;
        }

        let name = settings.resolve_tag_name("throws");
        let tag = doc.tags().iter().find(|tag| tag.kind.parsed() == name);
        if tag.is_some_and(|tag| tag.type_comment().0.is_none_or(|ty| ty.parsed() != "never")) {
            return;
        }
        if !is_async && body.is_some_and(|body| body.statements.iter().any(has_throw)) {
            let message = if tag.is_some() {
                format!("JSDoc @{name} declaration set to \"never\" but throw value found.")
            } else {
                format!("Missing JSDoc @{name} declaration.")
            };
            ctx.diagnostic(
                OxcDiagnostic::warn(message).with_label(Span::sized(doc.span.start - 3, 3)),
            );
        }
    }
}

// The lexer can mark a JSDoc inside a class or object literal as trailing
// trivia of the preceding token. Look before the function and its owning
// declaration so those comments are checked alongside standalone JSDoc.
fn associated_doc<'a>(node: &AstNode<'a>, ctx: &LintContext<'a>) -> Option<JSDoc<'a>> {
    let mut owner = node;
    loop {
        let mut end = owner.span().start;
        for comment in ctx.semantic().comments_range(..end).rev() {
            let gap = ctx.source_range(Span::new(comment.span.end, end));
            if !gap.trim().is_empty() {
                break;
            }
            if comment.is_line() {
                end = comment.span.start;
                continue;
            }
            let text = ctx.source_range(comment.span);
            if text.strip_prefix("/**").is_some_and(|s| s.starts_with(char::is_whitespace))
                && LineTerminatorSplitter::new(gap.trim_end_matches([' ', '\t'])).nth(1).is_none()
            {
                let span = Span::new(comment.span.start + 3, comment.span.end - 2);
                return Some(JSDoc::new(ctx.source_range(span), span));
            }
            return None;
        }
        let parent = ctx.nodes().parent_node(owner.id());
        if !matches!(
            parent.kind(),
            AstKind::VariableDeclarator(_)
                | AstKind::VariableDeclaration(_)
                | AstKind::MethodDefinition(_)
                | AstKind::ObjectMethodProperty(_)
                | AstKind::ObjectProperty(_)
                | AstKind::PropertyDefinition(_)
                | AstKind::ParenthesizedExpression(_)
                | AstKind::AssignmentExpression(_)
                | AstKind::ExpressionStatement(_)
                | AstKind::ExportDeclaration(_)
                | AstKind::ExportDefaultDeclaration(_)
        ) {
            return None;
        }
        owner = parent;
    }
}

fn replaces_docs(doc: &JSDoc, settings: &JSDocPluginSettings) -> bool {
    doc.tags().iter().any(|tag| {
        let name = tag.kind.parsed();
        (settings.ignore_replaces_docs && name.eq_ignore_ascii_case("ignore"))
            || (settings.override_replaces_docs && name.eq_ignore_ascii_case("override"))
            || (settings.implements_replaces_docs.unwrap_or(true)
                && name.eq_ignore_ascii_case("implements"))
            || (settings.augments_extends_replaces_docs
                && (name.eq_ignore_ascii_case("augments") || name.eq_ignore_ascii_case("extends")))
    })
}

// Match the upstream statement traversal. The try body is skipped even when
// there is only a finally clause. Throws in nested functions belong to that function.
fn has_throw(stmt: &Statement<'_>) -> bool {
    match stmt {
        Statement::ThrowStatement(_) => true,
        Statement::BlockStatement(block) => block.body.iter().any(has_throw),
        Statement::DoWhileStatement(s) => has_throw(&s.body),
        Statement::WhileStatement(s) => has_throw(&s.body),
        Statement::ForStatement(s) => has_throw(&s.body),
        Statement::ForInStatement(s) => has_throw(&s.body),
        Statement::ForOfStatement(s) => has_throw(&s.body),
        Statement::WithStatement(s) => has_throw(&s.body),
        Statement::LabeledStatement(s) => has_throw(&s.body),
        Statement::IfStatement(s) => {
            has_throw(&s.consequent) || s.alternate.as_ref().is_some_and(has_throw)
        }
        Statement::SwitchStatement(s) => {
            s.cases.iter().any(|case| case.consequent.iter().any(has_throw))
        }
        Statement::TryStatement(s) => {
            s.handler.as_ref().is_some_and(|handler| handler.body.body.iter().any(has_throw))
                || s.finalizer.as_ref().is_some_and(|block| block.body.iter().any(has_throw))
        }
        _ => false,
    }
}

#[test]
fn test() {
    use crate::tester::Tester;
    use serde_json::json;

    let pass = vec![
        ("/**not-jsdoc*/ function f() { throw 1; }", None, None),
        ("/** Read */ /* other */ function f() { throw 1; }", None, None),
        ("/** Read */\nfunction f() { function g() { throw 1; } }", None, None),
        ("/** @abstract */ function f() { throw 1; }", None, None),
        ("/** @type {Callback} */ function f() { throw 1; }", None, None),
        ("function undocumented() { throw 1; }", None, None),
        ("/** @throws {Error} */ function f() { throw 1; }", None, None),
        ("/** @throws {never} */ function f() {}", None, None),
        ("/** Read */ async function f() { throw 1; }", None, None),
        ("/** Read */ const f = () => () => { throw 1; };", None, None),
        ("/** Read */ function f() { try { throw 1; } catch {} }", None, None),
        ("/** Read */ function f() { try { throw 1; } finally {} }", None, None),
        ("/** @inheritDoc */ function f() { throw 1; }", None, None),
        ("/** @override */ class C { /** Read */ f() { throw 1; } }", None, None),
        ("/** @implements {I} */ function f() { throw 1; }", None, None),
        ("/** Read */\n\nfunction f() { throw 1; }", None, None),
        (
            "/** @internal */ function f() { throw 1; }",
            None,
            Some(json!({"settings":{"jsdoc":{"ignoreInternal":true}}})),
        ),
        ("/** @skip */ function f() { throw 1; }", Some(json!([{"exemptedBy":["skip"]}])), None),
        (
            "/** Read */ function f() { throw 1; }",
            Some(json!([{"contexts":["ArrowFunctionExpression"]}])),
            None,
        ),
    ];
    let fail = vec![
        ("/** Read */ function f() { throw 1; }", None, None),
        ("/** @throws {never} */ function f() { throw 1; }", None, None),
        (
            "/** Read */ const f = () => { while (true) throw 1; };",
            Some(json!([{"contexts":[{"context":"ArrowFunctionExpression"}]}])),
            None,
        ),
        ("/** Read */ function f() { do { throw 1; } while (x); }", None, None),
        ("/** Read */ function f(xs) { for (const x in xs) throw x; }", None, None),
        ("/** Read */ function f(xs) { for (const x of xs) throw x; }", None, None),
        ("/** Read */ function f(x) { with (x) { throw 1; } }", None, None),
        ("/** Read */ function f() { if (x) {} else { throw 1; } }", None, None),
        ("class C { /** Read */\n get prop() { throw 1; } }", None, None),
        ("const C = { /** Read */\n f() { throw 1; } };", None, None),
        ("class C { /** Read */ constructor() { throw 1; } }", None, None),
        ("/** Read */ const f = () => { try {} catch { throw 1; } };", None, None),
        ("/** Read */ function *f() { try {} finally { throw 1; } }", None, None),
        ("/** Read */ function f() { label: for (;;) { if (cond) throw 1; } }", None, None),
        ("/** Read */\nconst f = function() { switch (x) { case 1: throw 1; } };", None, None),
        ("/** @exception */ function f() { throw 1; }", None, None),
        (
            "/** @throws */ function f() {}",
            None,
            Some(json!({"settings":{"jsdoc":{"tagNamePreference":{"throws":false}}}})),
        ),
        (
            "/** Read */ function f() { throw 1; }",
            None,
            Some(json!({"settings":{"jsdoc":{"tagNamePreference":{"throws":"exception"}}}})),
        ),
    ];
    Tester::new(RequireThrows::NAME, RequireThrows::PLUGIN, pass, fail)
        .change_rule_path_extension("cjs")
        .test_and_snapshot();
}
