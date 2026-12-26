use oxc_ast::{
    AstKind,
    ast::{Expression, LogicalOperator, MemberExpression, UnaryOperator},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};

use crate::{AstNode, context::LintContext, rule::Rule, utils::is_same_expression};

#[derive(Debug, Default, Clone)]
pub struct NoDuplicateLogicalOperands;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports adjacent repeated references in `&&` and `||` expressions.
    ///
    /// ### Why is this bad?
    ///
    /// Repeating a condition can hide a typo or a missing check. Reading a
    /// property twice can invoke a getter twice, so the rule only suggests
    /// removing a duplicate property access.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// if (ready && ready) start();
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// if (ready && connected) start();
    /// ```
    NoDuplicateLogicalOperands,
    unicorn,
    suspicious,
    recommended,
    conditional_fix_suggestion,
    version = "next",
    short_description = "Disallow adjacent duplicate operands in logical expressions.",
);

impl Rule for NoDuplicateLogicalOperands {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::LogicalExpression(expr) = node.kind() else { return };
        if expr.operator == LogicalOperator::Coalesce {
            return;
        }
        let left = match expr.left.without_parentheses() {
            Expression::LogicalExpression(prev) if prev.operator == expr.operator => &prev.right,
            _ => &expr.left,
        };
        let a = left.get_inner_expression();
        let b = expr.right.get_inner_expression();
        if !simple_reference(a) || !simple_reference(b) || !is_same_expression(a, b, ctx) {
            return;
        }
        if ctx
            .nodes()
            .ancestors(node.id())
            .any(|parent| matches!(parent.kind(), AstKind::WithStatement(_)))
        {
            return;
        }
        let diagnostic = OxcDiagnostic::warn("This operand repeats the preceding condition.")
            .with_help("Remove the duplicate or check whether a different condition was intended.")
            .with_labels([
                left.span().label("First operand"),
                expr.right.span().label("Duplicate"),
            ]);
        let remove = Span::new(expr.left.span().end, expr.span.end);
        if ctx.comments_range(remove.start..remove.end).next().is_some() || needs_value(node, ctx) {
            ctx.diagnostic(diagnostic);
        } else if can_autofix(left, ctx) && can_autofix(&expr.right, ctx) {
            ctx.diagnostic_with_fix(diagnostic, |fixer| fixer.delete(&remove));
        } else {
            ctx.diagnostic_with_suggestion(diagnostic, |fixer| fixer.delete(&remove));
        }
    }
}

// An unresolved identifier or a global var can read a getter on globalThis.
fn can_autofix(expr: &Expression, ctx: &LintContext) -> bool {
    match expr.without_parentheses() {
        Expression::ThisExpression(_) => true,
        Expression::Identifier(id) => {
            let scoping = ctx.scoping();
            let Some(symbol) = scoping.get_reference(id.reference_id()).symbol_id() else {
                return false;
            };
            scoping.has_runtime_declaration(symbol)
                && (ctx.source_type().is_module()
                    || scoping.symbol_scope_id(symbol) != scoping.root_scope_id()
                    || scoping.symbol_flags(symbol).is_block_scoped())
        }
        _ => false,
    }
}

fn simple_reference(mut expr: &Expression) -> bool {
    loop {
        let Some(member) = expr.as_member_expression() else {
            return matches!(
                expr,
                Expression::Identifier(_) | Expression::ThisExpression(_) | Expression::Super(_)
            );
        };
        if member.optional() {
            return false;
        }
        if let MemberExpression::ComputedMemberExpression(computed) = member {
            let key = computed.expression.get_inner_expression();
            if !matches!(key, Expression::Identifier(_) | Expression::ThisExpression(_))
                && !key.is_literal()
                && member.static_property_name().is_none()
            {
                return false;
            }
        }
        expr = member.object().get_inner_expression();
    }
}

// A logical expression yields a value. A bare reference can change the receiver,
// turn indirect eval into direct eval, or change how delete and typeof behave.
fn needs_value(node: &AstNode, ctx: &LintContext) -> bool {
    let mut span = node.span();
    for parent in ctx.nodes().ancestors(node.id()) {
        match parent.kind() {
            AstKind::ParenthesizedExpression(_)
            | AstKind::TSAsExpression(_)
            | AstKind::TSSatisfiesExpression(_)
            | AstKind::TSTypeAssertion(_)
            | AstKind::TSNonNullExpression(_)
            | AstKind::TSInstantiationExpression(_) => span = parent.span(),
            AstKind::CallExpression(call) => return call.callee.span() == span,
            AstKind::TaggedTemplateExpression(tagged) => return tagged.tag.span() == span,
            AstKind::UnaryExpression(unary) => {
                return matches!(unary.operator, UnaryOperator::Delete | UnaryOperator::Typeof);
            }
            _ => return false,
        }
    }
    false
}

#[test]
fn test() {
    use crate::{fixer::FixKind, tester::Tester};

    let pass = vec![
        "foo[tag`bar`] || foo.bar;",
        "foo[`bar${value}`] || foo.bar;",
        "foo?.[`bar`] || foo.bar;",
        "foo && bar",
        "foo || bar",
        "foo && bar && foo",
        "foo && (foo && bar)",
        "foo ?? foo",
        "getValue() && getValue()",
        "getValue() || getValue()",
        "foo.bar() && foo.bar()",
        "foo + bar && foo + bar",
        "await foo && await foo",
        "foo++ && foo++",
        "(foo = bar) && (foo = bar)",
        "foo[bar()] && foo[bar()]",
        "foo[bar + baz] || foo[bar + baz]",
        "foo?.bar && foo?.bar",
        "foo?.[bar] || foo?.[bar]",
        "true && true",
        "0 || 0",
        "with (scope) {foo && foo;}", // {"sourceType": "script"}
        "x && y || y",
    ];

    let fail = vec![
        "new (Constructor || Constructor)()",
        "foo && foo",
        "foo || foo",
        "foo && bar && bar",
        "foo || bar || bar",
        "(foo) && (foo)",
        "this && this",
        "foo.bar && foo.bar",
        "foo.bar || foo.bar",
        "foo.bar.baz && foo.bar.baz",
        "foo && bar.baz && bar.baz",
        "this.foo && this.foo",
        "class Foo {#foo; method() {return this.#foo && this.#foo;}}",
        "class Foo extends Bar {method() {return super.foo && super.foo;}}",
        "foo[bar] && foo[bar]",
        r#"foo["bar"] || foo.bar"#,
        "(foo as boolean) && (foo as boolean)", // {"parser": parsers.typescript},
        "(foo as Foo) && (foo as Bar)",         // {"parser": parsers.typescript},
        "foo && (foo as Foo)",                  // {"parser": parsers.typescript},
        "(<boolean>foo) && (<boolean>foo)",     // {"parser": parsers.typescript},
        "foo! || foo!",                         // {"parser": parsers.typescript},
        "foo! && foo",                          // {"parser": parsers.typescript},
        "foo && foo!",                          // {"parser": parsers.typescript},
        "(foo satisfies boolean) && (foo satisfies boolean)", // {"parser": parsers.typescript},
        "foo && (foo satisfies Foo)",           // {"parser": parsers.typescript},
        "foo /* keep */ && foo",
        "foo && /* keep */ foo",
        "foo && bar /* keep */ && bar",
        "foo && (foo /* keep */)",
        "(foo /* keep */) && foo",
        "(obj.method || obj.method)()",
        "(eval && eval)('x')",
        "delete (obj.x || obj.x)",
        "typeof (undeclared || undeclared)",
        "(obj.tag && obj.tag)`x`",
        "(obj.method || obj.method)!()",
    ];
    let mut fix = vec![
        ("new (Constructor || Constructor)()", "new (Constructor)()", None, FixKind::Suggestion),
        ("let bar; foo && bar && bar", "let bar; foo && bar", None, FixKind::Fix),
        ("const x = 1; x || x", "const x = 1; x", None, FixKind::Fix),
        ("let x; (x /* keep */) && x", "let x; (x /* keep */)", None, FixKind::Fix),
        ("this || this", "this", None, FixKind::Fix),
        ("foo.bar && foo.bar", "foo.bar", None, FixKind::Suggestion),
        ("foo && (foo as Foo)", "foo", None, FixKind::Suggestion),
    ];
    for source in [
        "Object.defineProperty(globalThis, 'nextId', { get() { return ++count; } }); nextId && nextId",
        "declare const nextId: number; nextId && nextId",
    ] {
        fix.push((source, source, None, FixKind::Fix));
    }
    for source in [
        "(obj.method || obj.method)()",
        "(eval && eval)('x')",
        "delete (obj.x || obj.x)",
        "typeof (undeclared || undeclared)",
        "foo && /* keep */ foo",
        "(obj.method || obj.method)!()",
    ] {
        fix.push((source, source, None, FixKind::All));
    }
    Tester::new(NoDuplicateLogicalOperands::NAME, NoDuplicateLogicalOperands::PLUGIN, pass, fail)
        .change_rule_path_extension("ts")
        .expect_fix(fix)
        .test_and_snapshot();
}
