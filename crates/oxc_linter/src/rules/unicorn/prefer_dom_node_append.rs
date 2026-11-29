use oxc_ast::{AstKind, ast::MemberExpression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{AstNode, context::LintContext, rule::Rule};

/// Returns `true` if the value of `node` is discarded, i.e. it is a direct
/// child of an expression statement (or of an optional chain used as one).
///
/// `Node#appendChild()` returns the appended node while `ParentNode#append()`
/// returns `undefined`, so the rewrite is only a safe fix when the call's
/// value is not used.
///
/// Mirrors `isValueNotUsable` from eslint-plugin-unicorn's
/// `prefer-dom-node-append` rule.
fn is_value_not_usable(node: &AstNode<'_>, ctx: &LintContext<'_>) -> bool {
    let parent_node = ctx.nodes().parent_node(node.id());
    let grandparent_node = ctx.nodes().parent_node(parent_node.id());
    matches!(
        (parent_node.kind(), grandparent_node.kind()),
        (AstKind::ExpressionStatement(_), _)
            | (AstKind::ChainExpression(_), AstKind::ExpressionStatement(_))
    )
}

fn prefer_dom_node_append_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Prefer `Node#append()` over `Node#appendChild()` for DOM nodes.")
        .with_help("Replace `Node#appendChild()` with `Node#append()`.")
        .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferDomNodeAppend;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Enforces the use of, for example, `document.body.append(div);` over `document.body.appendChild(div);` for DOM nodes.
    ///
    /// ### Why is this bad?
    ///
    /// There are [some advantages of using `Node#append()`](https://developer.mozilla.org/en-US/docs/Web/API/ParentNode/append), like the ability to append multiple nodes and to append both [`DOMString`](https://developer.mozilla.org/en-US/docs/Web/API/DOMString) and DOM node objects.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// foo.appendChild(bar);
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// foo.append(bar);
    /// ```
    PreferDomNodeAppend,
    unicorn,
    pedantic,
    recommended,
    conditional_fix,
    version = "0.0.18",
    short_description = "Enforces the use of, for example, `document.body.append(div);` over `document.body.appendChild(div);` for DOM nodes.",
);

impl Rule for PreferDomNodeAppend {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(call_expr) = node.kind() else {
            return;
        };

        if call_expr.optional {
            return;
        }

        let Some(member_expr) = call_expr.callee.get_member_expr() else {
            return;
        };

        let span = match member_expr {
            MemberExpression::StaticMemberExpression(v) => {
                if !matches!(v.property.name.as_str(), "appendChild") {
                    return;
                }
                v.property.span
            }
            _ => return,
        };

        if call_expr.arguments.len() != 1 {
            return;
        }

        if call_expr.arguments[0].is_spread() {
            return;
        }

        let diagnostic = prefer_dom_node_append_diagnostic(span);
        if is_value_not_usable(node, ctx) {
            // `Node#appendChild()` returns the appended node while
            // `ParentNode#append()` returns `undefined`, so only rewrite when
            // the call's return value is discarded.
            ctx.diagnostic_with_fix(diagnostic, |fixer| fixer.replace(span, "append"));
        } else {
            ctx.diagnostic(diagnostic);
        }
    }
}

#[test]
fn test() {
    use crate::fixer::FixKind;
    use crate::tester::Tester;

    let pass = vec![
        "parent.append(child);",
        "new parent.appendChild(child);",
        "appendChild(child);",
        "parent['appendChild'](child);",
        "parent[appendChild](child);",
        "parent.foo(child);",
        "parent.appendChild(one, two);",
        "parent.appendChild();",
        "parent.appendChild(...argumentsArray)",
        "parent.appendChild?.(child)",
    ];

    let fail = vec![
        "node.appendChild(child);",
        "document.body.appendChild(child);",
        "node.appendChild(foo)",
        "const foo = node.appendChild(child);",
        "console.log(node.appendChild(child));",
        "node.appendChild(child).appendChild(grandchild);",
        r#"node.appendChild(child) || "foo";"#,
        "node.appendChild(child) + 0;",
        "node.appendChild(child) + 0;",
        "+node.appendChild(child);",
        r#"node.appendChild(child) ? "foo" : "bar";"#,
        "if (node.appendChild(child)) {}",
        "const foo = [node.appendChild(child)]",
        "const foo = { bar: node.appendChild(child) }",
        "function foo() { return node.appendChild(child); }",
        "const foo = () => { return node.appendChild(child); }",
        "foo(bar = node.appendChild(child))",
        "node?.appendChild(child);",
        "() => node?.appendChild(child)",
    ];

    let fix = vec![
        ("node.appendChild(child);", "node.append(child);", None, FixKind::Fix),
        // The return value is used by the outer call, so only the outer call
        // (whose value is discarded by the expression statement) is fixed.
        (
            "node.appendChild(child).appendChild(grandchild);",
            "node.appendChild(child).append(grandchild);",
            None,
            FixKind::Fix,
        ),
        ("node?.appendChild(child);", "node?.append(child);", None, FixKind::Fix),
        // The return value is used, so the rewrite is not applied as a fix
        // (`append()` returns `undefined` while `appendChild()` returns the node).
        (
            "function foo() { return node.appendChild(child); }",
            "function foo() { return node.appendChild(child); }",
            None,
            FixKind::Fix,
        ),
        (
            "const foo = [node.appendChild(child)]",
            "const foo = [node.appendChild(child)]",
            None,
            FixKind::Fix,
        ),
    ];

    Tester::new(PreferDomNodeAppend::NAME, PreferDomNodeAppend::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
