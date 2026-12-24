use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use oxc_ast::{
    AstKind,
    ast::{
        Argument, BinaryExpression, CallExpression, Expression, NullLiteral, SwitchStatement,
        VariableDeclarator,
    },
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::BinaryOperator;

use crate::{
    AstNode,
    ast_util::{is_method_call, iter_outer_expressions},
    context::LintContext,
    fixer::{RuleFix, RuleFixer},
    rule::{DefaultRuleConfig, Rule},
};

fn no_null_diagnostic(null: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn("Do not use `null` literals").with_label(null)
}

#[derive(Debug, Clone, JsonSchema, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoNull {
    /// When set to `true`, the rule will also check strict equality/inequality comparisons (`===` and `!==`) against `null`.
    check_strict_equality: bool,
    /// When set to `true`, disallow the use of `null` as a direct function call or constructor argument.
    check_arguments: bool,
}

impl Default for NoNull {
    fn default() -> Self {
        Self { check_strict_equality: false, check_arguments: true }
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow the use of the `null` literal, to encourage using `undefined` instead.
    ///
    /// ### Why is this bad?
    ///
    /// There are some reasons for using `undefined` instead of `null`.
    /// - From experience, most developers use `null` and `undefined` inconsistently and interchangeably, and few know when to use which.
    /// - Supporting both `null` and `undefined` complicates input validation.
    /// - Using `null` makes TypeScript types more verbose: `type A = {foo?: string | null}` vs `type A = {foo?: string}`.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// let foo = null;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// let foo
    /// ```
    NoNull,
    unicorn,
    style,
    conditional_dangerous_fix,
    config = NoNull,
    version = "0.0.21",
    short_description =
        "Disallow the use of the `null` literal, to encourage using `undefined` instead.",
);

fn match_null_arg(call_expr: &CallExpression, index: usize, span: Span) -> bool {
    match call_expr
        .arguments
        .get(index)
        .and_then(Argument::as_expression)
        .map(Expression::get_inner_expression)
    {
        Some(Expression::NullLiteral(null_lit)) => span.contains_inclusive(null_lit.span),
        _ => false,
    }
}

fn match_direct_null_arg(arguments: &[Argument], span: Span) -> bool {
    arguments
        .iter()
        .filter_map(Argument::as_expression)
        .any(|expr| matches!(expr.get_inner_expression(), Expression::NullLiteral(null_lit) if span.contains_inclusive(null_lit.span)))
}

impl NoNull {
    fn diagnose_binary_expression(
        &self,
        ctx: &LintContext,
        null_literal: &NullLiteral,
        binary_expr: &BinaryExpression,
    ) {
        match binary_expr.operator {
            // `if (foo != null) {}`
            BinaryOperator::Equality | BinaryOperator::Inequality => {
                ctx.diagnostic_with_dangerous_fix(no_null_diagnostic(null_literal.span), |fixer| {
                    fix_null(fixer, null_literal)
                });
            }

            // `if (foo !== null) {}`
            BinaryOperator::StrictEquality | BinaryOperator::StrictInequality => {
                if self.check_strict_equality {
                    ctx.diagnostic_with_dangerous_fix(
                        no_null_diagnostic(null_literal.span),
                        |fixer| fix_null(fixer, null_literal),
                    );
                }
            }
            _ => {
                ctx.diagnostic_with_dangerous_fix(no_null_diagnostic(null_literal.span), |fixer| {
                    fix_null(fixer, null_literal)
                });
            }
        }
    }
}

fn diagnose_variable_declarator(
    ctx: &LintContext,
    null_literal: &NullLiteral,
    variable_declarator: &VariableDeclarator,
    parent_kind: Option<AstKind>,
) {
    // `let foo = null;`
    if matches!(&variable_declarator.init, Some(Expression::NullLiteral(expr)) if expr.span == null_literal.span)
        && matches!(parent_kind, Some(AstKind::VariableDeclaration(var_declaration)) if !var_declaration.kind.is_const() )
    {
        ctx.diagnostic_with_dangerous_fix(no_null_diagnostic(null_literal.span), |fixer| {
            fixer.delete_range(Span::new(
                variable_declarator.id.span_in(ctx.row_context()).end,
                null_literal.span.end,
            ))
        });

        return;
    }

    // `const foo = null`
    ctx.diagnostic_with_dangerous_fix(no_null_diagnostic(null_literal.span), |fixer| {
        fix_null(fixer, null_literal)
    });
}

fn match_call_expression_pass_case(null_literal: &NullLiteral, call_expr: &CallExpression) -> bool {
    // `Object.create(null)`, `Object.create(null, foo)`
    if is_method_call(call_expr, Some(&["Object"]), Some(&["create"]), Some(1), Some(2))
        && !call_expr.optional
        && !matches!(&call_expr.callee, Expression::ComputedMemberExpression(_))
        && match_null_arg(call_expr, 0, null_literal.span)
    {
        return true;
    }

    // `useRef(null)`
    if let Expression::Identifier(ident) = &call_expr.callee
        && ident.name == "useRef"
        && call_expr.arguments.len() == 1
        && !call_expr.optional
    {
        return true;
    }

    // `React.useRef(null)`
    if is_method_call(call_expr, Some(&["React"]), Some(&["useRef"]), Some(1), Some(1))
        && !call_expr.optional
    {
        return true;
    }

    // `foo.insertBefore(bar, null)`
    if is_method_call(call_expr, None, Some(&["insertBefore"]), Some(2), Some(2))
        && !call_expr
            .arguments
            .iter()
            .any(|argument| matches!(argument, Argument::SpreadElement(_)))
        && !call_expr.optional
        && !matches!(&call_expr.callee, Expression::ComputedMemberExpression(_))
        && match_null_arg(call_expr, 1, null_literal.span)
    {
        return true;
    }

    false
}

impl Rule for NoNull {
    fn from_configuration(value: Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::NullLiteral(null_literal) = node.kind() else {
            return;
        };

        let mut parents = iter_outer_expressions(ctx.nodes(), node.id());
        let Some(parent_kind) = parents.next() else {
            ctx.diagnostic_with_dangerous_fix(no_null_diagnostic(null_literal.span), |fixer| {
                fix_null(fixer, null_literal)
            });
            return;
        };

        let grandparent_kind = parents.next();
        match (parent_kind, grandparent_kind) {
            (AstKind::CallExpression(call_expr), _)
                if match_call_expression_pass_case(null_literal, call_expr) =>
            {
                // no violation
            }
            (AstKind::CallExpression(call_expr), _)
                if !self.check_arguments
                    && match_direct_null_arg(&call_expr.arguments, null_literal.span) =>
            {
                // no violation
            }
            (AstKind::NewExpression(new_expr), _)
                if !self.check_arguments
                    && match_direct_null_arg(&new_expr.arguments, null_literal.span) =>
            {
                // no violation
            }
            (AstKind::BinaryExpression(binary_expr), _) => {
                self.diagnose_binary_expression(ctx, null_literal, binary_expr);
            }
            (AstKind::VariableDeclarator(decl), _) => {
                diagnose_variable_declarator(ctx, null_literal, decl, grandparent_kind);
            }
            (AstKind::ReturnStatement(_), _) => {
                ctx.diagnostic_with_dangerous_fix(no_null_diagnostic(null_literal.span), |fixer| {
                    let mut null_span = null_literal.span;
                    // Find the last parent that is a TSAsExpression (`null as any`) or TSNonNullExpression (`null!`)
                    for parent in ctx.nodes().ancestors(node.id()) {
                        let parent = parent.kind();
                        if matches!(
                            parent,
                            AstKind::TSAsExpression(_) | AstKind::TSNonNullExpression(_)
                        ) {
                            null_span = parent.span();
                        }
                        if matches!(parent, AstKind::ReturnStatement(_)) {
                            break;
                        }
                    }

                    fixer.delete(&null_span)
                });
            }
            (AstKind::SwitchCase(_), Some(AstKind::SwitchStatement(switch))) => {
                ctx.diagnostic_with_dangerous_fix(no_null_diagnostic(null_literal.span), |fixer| {
                    try_fix_case(fixer, null_literal, switch)
                });
            }
            _ => {
                ctx.diagnostic_with_dangerous_fix(no_null_diagnostic(null_literal.span), |fixer| {
                    fix_null(fixer, null_literal)
                });
            }
        }
    }
}

fn fix_null(fixer: RuleFixer<'_, '_>, null: &NullLiteral) -> RuleFix {
    fixer.replace(null.span, "undefined")
}

fn try_fix_case(
    fixer: RuleFixer<'_, '_>,
    null: &NullLiteral,
    switch: &SwitchStatement<'_>,
) -> RuleFix {
    let also_has_undefined = switch
        .cases
        .iter()
        .filter_map(|case| case.test.as_ref())
        .any(|test| test.get_inner_expression().is_undefined());
    if also_has_undefined { fixer.noop() } else { fixer.replace(null.span, "undefined") }
}

#[test]
fn test() {
    use crate::tester::Tester;

    fn check_strict_equality(option: bool) -> serde_json::Value {
        serde_json::json!([{
            "checkStrictEquality": option,
        }])
    }
    fn check_arguments(option: bool) -> serde_json::Value {
        serde_json::json!([{
            "checkArguments": option,
        }])
    }
    fn check_arguments_and_strict_equality() -> serde_json::Value {
        serde_json::json!([{
            "checkArguments": false,
            "checkStrictEquality": true,
        }])
    }

    let pass = vec![
        ("let foo", None),
        ("Object.create(null)", None),
        ("Object.create(null as any)", None),
        ("Object.create(null, {foo: {value:1}})", None),
        ("let insertedNode = parentNode.insertBefore(newNode, null)", None),
        ("let insertedNode = parentNode?.insertBefore(newNode, null)", None),
        ("const foo = \"null\";", None),
        ("Object.create()", None),
        ("Object.create(bar)", None),
        ("Object.create(\"null\")", None),
        ("useRef(null)", None),
        ("useRef(((((null)))))", None),
        ("useRef(null as unknown as HTMLElement)", None),
        ("React.useRef(null)", None),
        ("if (foo === null) {}", None),
        ("if (null === foo) {}", None),
        ("if (foo !== null) {}", None),
        ("if (null !== foo) {}", None),
        ("foo = Object.create(null)", None),
        ("if (foo === null) {}", Some(check_strict_equality(false))),
        ("if (null === foo) {}", Some(check_strict_equality(false))),
        ("if (foo !== null) {}", Some(check_strict_equality(false))),
        ("if (null !== foo) {}", Some(check_strict_equality(false))),
        ("if (foo === null || foo === undefined) {}", None),
        ("foo(null)", Some(check_arguments(false))),
        ("foo(bar, null)", Some(check_arguments(false))),
        ("drawingManager.setMap(null)", Some(check_arguments(false))),
        ("markers[index].setMap(null)", Some(check_arguments(false))),
        ("object?.method?.(null)", Some(check_arguments(false))),
        ("foo?.(null)", Some(check_arguments(false))),
        ("new HttpResponse(null)", Some(check_arguments(false))),
        ("new HttpResponse(body, null)", Some(check_arguments(false))),
    ];

    let fail = vec![
        ("const foo = null", None),
        ("foo(null)", None),
        ("if (foo == null) {}", None),
        ("if (foo != null) {}", None),
        ("if (null == foo) {}", None),
        ("if (null != foo) {}", None),
        ("let curr;\nwhile (curr != null) { curr = stack.pop() }", None),
        // Suggestion `ReturnStatement`
        (
            "function foo() {
            return null;
            }",
            None,
        ),
        // Suggestion `VariableDeclaration`
        ("let foo = null;", None),
        ("var foo = null;", None),
        ("var foo = 1, bar = null, baz = 2;", None),
        ("const foo = null;", None),
        ("const foo = null;", Some(check_arguments(false))),
        (
            "function foo() {
            return null;
            }",
            Some(check_arguments(false)),
        ),
        ("if (foo === null) {}", Some(check_arguments_and_strict_equality())),
        ("foo([null])", Some(check_arguments(false))),
        ("foo(bar ?? null)", Some(check_arguments(false))),
        ("foo(...[null])", Some(check_arguments(false))),
        ("new HttpResponse([null])", Some(check_arguments(false))),
        // `checkStrictEquality`
        ("if (foo === null) {}", Some(check_strict_equality(true))),
        ("if (null === foo) {}", Some(check_strict_equality(true))),
        ("if (foo !== null) {}", Some(check_strict_equality(true))),
        ("if (null !== foo) {}", Some(check_strict_equality(true))),
        // Not `CallExpression`
        ("new Object.create(null)", None),
        ("new foo.insertBefore(bar, null)", None),
        // Not `MemberExpression`
        ("create(null)", None),
        ("insertBefore(bar, null)", None),
        // `callee.property` is not a `Identifier`
        ("Object['create'](null)", None),
        ("foo['insertBefore'](bar, null)", None),
        // Computed
        ("Object[create](null)", None),
        ("foo[insertBefore](bar, null)", None),
        ("Object[null](null)", None),
        // Not matching method
        ("Object.notCreate(null)", None),
        ("foo.notInsertBefore(foo, null)", None),
        // Not `Object`
        ("NotObject.create(null)", None),
        // `callee.object.type` is not a `Identifier`
        ("lib.Object.create(null)", None),
        // More/Less arguments
        ("Object.create(...[null])", None),
        ("Object.create(null, bar, extraArgument)", None),
        ("foo.insertBefore(null)", None),
        ("foo.insertBefore(null as any)", None),
        ("foo.insertBefore(foo, null, bar)", None),
        ("foo.insertBefore(...[foo], null)", None),
        // Not in right position
        ("foo.insertBefore(null, bar)", None),
        ("Object.create(bar, null)", None),
    ];

    let fix = vec![
        ("let x = null;", "let x;", None),
        ("let x = null as any;", "let x = undefined as any;", None),
        ("if (foo == null) {}", "if (foo == undefined) {}", None),
        ("if (foo != null) {}", "if (foo != undefined) {}", None),
        ("if (foo == null) {}", "if (foo == undefined) {}", Some(check_strict_equality(true))),
        (
            "
            let isNullish;
            switch (foo) {
                case null:
                case undefined:
                    isNullish = true;
                    break;
                default:
                    isNullish = false;
                    break;
            }
            ",
            "
            let isNullish;
            switch (foo) {
                case null:
                case undefined:
                    isNullish = true;
                    break;
                default:
                    isNullish = false;
                    break;
            }
            ",
            None,
        ),
        // FIXME
        (
            "if (foo === null || foo === undefined) {}",
            "if (foo === undefined || foo === undefined) {}",
            Some(check_strict_equality(true)),
        ),
        ("() => { return null! }", "() => { return  }", None),
        ("() => { return null as any as typeof Array }", "() => { return  }", None),
        (
            r"const newDecorations = enabled ?
    this._debugService.getModel().getBreakpoints().map(breakpoint => {
        const parsed = test()
        if (!parsed ) {
            return null;
        }
        return { handle: parsed.handle};
    }).filter(x => !!x) as INotebookDeltaDecoration[]
    : [];",
            r"const newDecorations = enabled ?
    this._debugService.getModel().getBreakpoints().map(breakpoint => {
        const parsed = test()
        if (!parsed ) {
            return ;
        }
        return { handle: parsed.handle};
    }).filter(x => !!x) as INotebookDeltaDecoration[]
    : [];",
            None,
        ),
    ];
    Tester::new(NoNull::NAME, NoNull::PLUGIN, pass, fail).expect_fix(fix).test_and_snapshot();
}
