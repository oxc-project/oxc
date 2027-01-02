use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{AstKind, ast::UpdateOperator};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{
    AstNode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
};

fn no_plusplus_diagnostic(span: Span, operator: UpdateOperator) -> OxcDiagnostic {
    let diagnostic = OxcDiagnostic::warn(format!(
        "Unary operator '{operator}' used.",
        operator = operator.as_str()
    ))
    .with_label(span);

    match operator {
        UpdateOperator::Increment => {
            diagnostic.with_help("Use the assignment operator `+=` instead.")
        }
        UpdateOperator::Decrement => {
            diagnostic.with_help("Use the assignment operator `-=` instead.")
        }
    }
}

#[derive(Debug, Default, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoPlusplus {
    /// Whether to allow `++` and `--` in for loop afterthoughts.
    allow_for_loop_afterthoughts: bool,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow the unary operators `++` and `--`.
    ///
    /// ### Why is this bad?
    ///
    /// Because the unary `++` and `--` operators are subject to automatic semicolon insertion, differences in whitespace
    /// can change the semantics of source code. For example, these two code blocks are not equivalent:
    ///
    /// ```js
    /// var i = 10;
    /// var j = 20;
    ///
    /// i ++
    /// j
    /// // => i = 11, j = 20
    /// ```
    ///
    /// ```js
    /// var i = 10;
    /// var j = 20;
    ///
    /// i
    /// ++
    /// j
    /// // => i = 10, j = 21
    /// ```
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// var x = 0; x++;
    /// var y = 0; y--;
    /// for (let i = 0; i < l; i++) {
    ///     doSomething(i);
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// var x = 0; x += 1;
    /// var y = 0; y -= 1;
    /// for (let i = 0; i < l; i += 1) {
    ///    doSomething(i);
    /// }
    /// ```
    NoPlusplus,
    eslint,
    restriction,
    // This is not guaranteed to rewrite the code in a way that is equivalent.
    // For example, `++i` and `i++` will be rewritten as `i += 1` even though they are not the same.
    // If the code depends on the order of evaluation, then this might break it.
    conditional_suggestion,
    config = NoPlusplus,
    version = "0.9.5",
    short_description = "Disallow the unary operators `++` and `--`.",
);

impl Rule for NoPlusplus {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::UpdateExpression(expr) = node.kind() else {
            return;
        };

        if self.allow_for_loop_afterthoughts && is_for_loop_afterthought(node, ctx) {
            return;
        }

        let ident = expr.argument.get_identifier_name();
        if ident.is_some() {
            let operator = match expr.operator {
                UpdateOperator::Increment => "+=",
                UpdateOperator::Decrement => "-=",
            };
            let source = expr.argument.span().source_text(ctx.source_text());
            let replacement = if needs_parentheses(node, ctx) {
                format!("({source} {operator} 1)")
            } else {
                format!("{source} {operator} 1")
            };
            ctx.diagnostic_with_suggestion(
                no_plusplus_diagnostic(expr.span, expr.operator),
                |fixer| fixer.replace(expr.span, replacement),
            );
        } else {
            ctx.diagnostic(no_plusplus_diagnostic(expr.span, expr.operator));
        }
    }
}

/// Whether an assignment expression must be parenthesized to replace `node`,
/// e.g. `1 + i++` -> `1 + (i += 1)`.
fn needs_parentheses(node: &AstNode, ctx: &LintContext) -> bool {
    let span = node.span();
    match ctx.nodes().parent_kind(node.id()) {
        AstKind::BinaryExpression(_)
        | AstKind::LogicalExpression(_)
        | AstKind::UnaryExpression(_)
        | AstKind::AwaitExpression(_)
        | AstKind::StaticMemberExpression(_)
        | AstKind::PrivateFieldExpression(_)
        | AstKind::TaggedTemplateExpression(_)
        | AstKind::TSAsExpression(_)
        | AstKind::TSSatisfiesExpression(_)
        | AstKind::TSNonNullExpression(_)
        | AstKind::TSTypeAssertion(_)
        | AstKind::TSInstantiationExpression(_) => true,
        AstKind::ConditionalExpression(conditional) => conditional.test.span() == span,
        AstKind::ComputedMemberExpression(member) => member.object.span() == span,
        AstKind::CallExpression(call) => call.callee.span() == span,
        AstKind::NewExpression(new) => new.callee.span() == span,
        _ => false,
    }
}

/// Determines whether the given node is considered to be a for loop "afterthought" by the logic of this rule.
/// In particular, it returns `true` if the given node is either:
///   - The update node of a `ForStatement`: for (;; i++) {}
///   - An operand of a sequence expression that is the update node: for (;; foo(), i++) {}
///   - An operand of a sequence expression that is child of another sequence expression, etc.,
///     up to the sequence expression that is the update node: for (;; foo(), (bar(), (baz(), i++))) {}
fn is_for_loop_afterthought(node: &AstNode, ctx: &LintContext) -> bool {
    let mut span = node.kind().span();
    let mut cur = ctx.nodes().parent_node(node.id());

    while let AstKind::SequenceExpression(_) | AstKind::ParenthesizedExpression(_) = cur.kind() {
        span = cur.kind().span();
        cur = ctx.nodes().parent_node(cur.id());
    }

    let AstKind::ForStatement(stmt) = cur.kind() else {
        return false;
    };
    stmt.update.as_ref().is_some_and(|update| update.span() == span)
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("var foo = 0; foo=+1;", None),
        ("var foo = 0; foo+=1;", None),
        ("var foo = 0; foo-=1;", None),
        ("var foo = 0; foo=+1;", Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }]))),
        (
            "for (i = 0; i < l; i++) { console.log(i); }",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            "for (var i = 0, j = i + 1; j < example.length; i++, j++) {}",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        ("for (;; i--, foo());", Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }]))),
        ("for (;; foo(), --i);", Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }]))),
        (
            "for (;; foo(), ++i, bar);",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            "for (;; i++, (++j, k--));",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            "for (;; foo(), (bar(), i++), baz());",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            "for (;; (--i, j += 2), bar = j + 1);",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            "for (;; a, (i--, (b, ++j, c)), d);",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
    ];

    let fail = vec![
        ("var foo = 0; foo++;", None),
        ("var foo = 0; foo--;", None),
        ("var foo = 0; --foo;", None),
        ("var foo = 0; ++foo;", None),
        ("for (i = 0; i < l; i++) { console.log(i); }", None),
        ("for (i = 0; i < l; foo, i++) { console.log(i); }", None),
        ("var foo = 0; foo++;", Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }]))),
        (
            "for (i = 0; i < l; i++) { v++; }",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        ("for (i++;;);", Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }]))),
        ("for (;--i;);", Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }]))),
        ("for (;;) ++i;", Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }]))),
        ("for (;; i = j++);", Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }]))),
        ("for (;; i++, f(--j));", Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }]))),
        (
            "for (;; foo + (i++, bar));",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        ("for (i++;; j++);", Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }]))),
        ("for (;i--; j++);", Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }]))),
    ];

    let fix = vec![
        ("var foo = 0; foo++;", "var foo = 0; foo += 1;", None),
        ("var foo = 0; foo--;", "var foo = 0; foo -= 1;", None),
        ("var foo = 0; --foo;", "var foo = 0; foo -= 1;", None),
        ("var foo = 0; ++foo;", "var foo = 0; foo += 1;", None),
        (
            "for (i = 0; i < l; i++) { console.log(i); }",
            "for (i = 0; i < l; i += 1) { console.log(i); }",
            None,
        ),
        (
            "for (i = 0; i < l; foo, i++) { console.log(i); }",
            "for (i = 0; i < l; foo, i += 1) { console.log(i); }",
            None,
        ),
        (
            "var foo = 0; foo++;",
            "var foo = 0; foo += 1;",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            "for (i = 0; i < l; i++) { v++; }",
            "for (i = 0; i < l; i++) { v += 1; }",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            "for (i++;;);",
            "for (i += 1;;);",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            "for (;--i;);",
            "for (;i -= 1;);",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            "for (;;) ++i;",
            "for (;;) i += 1;",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            "for (;; i = j++);",
            "for (;; i = j += 1);",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            // Do not fix if part of a function call like f(--j)
            "for (;; i++, f(--j));",
            "for (;; i++, f(j -= 1));",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            "for (;; foo + (i++, bar));",
            "for (;; foo + (i += 1, bar));",
            Some(serde_json::json!([{ "allowForLoopAfterthoughts": true }])),
        ),
        (
            // Do not fix if part of property definition
            "let x = 0; let y = { foo: x++ };",
            "let x = 0; let y = { foo: x += 1 };",
            None,
        ),
        ("a.b++;", "a.b += 1;", None),
        ("let i = 0; const n = 1 + i++;", "let i = 0; const n = 1 + (i += 1);", None),
        ("let i = 0; const n = !i--;", "let i = 0; const n = !(i -= 1);", None),
        ("let i = 0; i++ ? a : b;", "let i = 0; (i += 1) ? a : b;", None),
        ("let i = 0; c ? i++ : i--;", "let i = 0; c ? i += 1 : i -= 1;", None),
        ("let i = 0; f(i++).x;", "let i = 0; f(i += 1).x;", None),
        ("let i = 0; a[i++];", "let i = 0; a[i += 1];", None),
        ("let i = 0; async () => await i++;", "let i = 0; async () => await (i += 1);", None),
        ("let i = 0; i++ as number;", "let i = 0; (i += 1) as number;", None),
    ];

    Tester::new(NoPlusplus::NAME, NoPlusplus::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
