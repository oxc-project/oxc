use itertools::Itertools;

use oxc_ast::{
    AstKind,
    ast::{
        BindingPattern, CallExpression, ChainElement, Expression, IdentifierReference, NewTarget,
        Statement, ThisExpression, VariableDeclarationKind,
    },
};
use oxc_ast_visit::VisitJs;
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_syntax::operator::{BinaryOperator, UnaryOperator};

use crate::{
    AstNode,
    ast_util::{
        call_expr_method_callee_info, get_declaration_of_variable, is_method_call,
        variable_declaration_kind,
    },
    context::LintContext,
    rule::Rule,
    utils::is_known_non_indexed_receiver,
};

fn prefer_includes_diagnostic(span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(
        "Prefer `includes()` over `indexOf()` when checking for existence or non-existence.",
    )
    .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferIncludes;

#[derive(Debug, Clone, Copy)]
enum ComparisonKind {
    // `indexOf(...) != -1` / `!== -1`
    ExistsOrUndefined,
    // `indexOf(...) > -1` / `>= 0`
    ExistsOnly,
    // `indexOf(...) == -1` / `=== -1` / `< 0`
    NotExistsOnly,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Prefer `includes()` over `indexOf()` or `some()` for membership checks.
    /// This includes `some()` callbacks that compare an element to a value using `===`.
    ///
    /// ### Why is this bad?
    ///
    /// The `.includes()` method is more readable and less error-prone than `.indexOf()`.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// if (str.indexOf('foo') !== -1) { }
    /// array.some(x => x === 'foo');
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// if (str.includes('foo')) { }
    /// array.includes('foo');
    /// ```
    ///
    /// ### Notes
    ///
    /// In TypeScript, `some()` over an array literal asserted with `as const`
    /// is only reported when the compared value is syntactically one of the
    /// literal elements, because `.includes()` on such a tuple only accepts
    /// those literal types and the linter has no type information to check
    /// the compared value's type.
    PreferIncludes,
    unicorn,
    style,
    recommended,
    conditional_suggestion,
    version = "0.0.18",
    short_description = "Prefer `includes()` over `indexOf()` or `some()` for membership checks.",
);

impl Rule for PreferIncludes {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let bin_expr = match node.kind() {
            AstKind::CallExpression(call) => {
                check_some(call, ctx);
                return;
            }
            AstKind::BinaryExpression(binary) => binary,
            _ => return,
        };

        if let Some(left_call_expr) = (match bin_expr.left.without_parentheses() {
            Expression::CallExpression(call_expr) => Some(call_expr),
            Expression::ChainExpression(chain_expr) => match &chain_expr.expression {
                ChainElement::CallExpression(call_expr) => Some(call_expr),
                _ => None,
            },
            _ => None,
        }) && is_method_call(left_call_expr, None, Some(&["indexOf"]), None, Some(2))
        {
            let comparison_kind = match bin_expr.operator {
                BinaryOperator::StrictInequality | BinaryOperator::Inequality
                    if is_negative_one(bin_expr.right.without_parentheses()) =>
                {
                    Some(ComparisonKind::ExistsOrUndefined)
                }
                BinaryOperator::GreaterThan
                    if is_negative_one(bin_expr.right.without_parentheses()) =>
                {
                    Some(ComparisonKind::ExistsOnly)
                }
                BinaryOperator::StrictEquality | BinaryOperator::Equality
                    if is_negative_one(bin_expr.right.without_parentheses()) =>
                {
                    Some(ComparisonKind::NotExistsOnly)
                }
                BinaryOperator::GreaterEqualThan
                    if bin_expr.right.without_parentheses().is_specific_raw_number_literal("0") =>
                {
                    Some(ComparisonKind::ExistsOnly)
                }
                BinaryOperator::LessThan
                    if bin_expr.right.without_parentheses().is_specific_raw_number_literal("0") =>
                {
                    Some(ComparisonKind::NotExistsOnly)
                }
                _ => None,
            };

            if let Some(comparison_kind) = comparison_kind
                && let Some((callee_span, _)) = call_expr_method_callee_info(left_call_expr)
                && let Some(member_expr) =
                    left_call_expr.callee.get_inner_expression().as_member_expression()
            {
                let object_text = ctx.source_range(member_expr.object().span());
                let member_operator = if member_expr.optional() { "?." } else { "." };
                let call_operator = if left_call_expr.optional { "?.(" } else { "(" };
                let has_optional_chain = left_call_expr.optional || member_expr.optional();

                let fix_span = bin_expr.span;
                ctx.diagnostic_with_suggestion(prefer_includes_diagnostic(callee_span), |fixer| {
                    let args_text = left_call_expr
                        .arguments
                        .iter()
                        .map(|arg| ctx.source_range(arg.span()))
                        .join(", ");

                    let includes_call = format!(
                        "{object_text}{member_operator}includes{call_operator}{args_text})"
                    );

                    let replacement = if has_optional_chain {
                        match comparison_kind {
                            ComparisonKind::ExistsOrUndefined => {
                                format!("{includes_call} !== false")
                            }
                            ComparisonKind::ExistsOnly => format!("{includes_call} === true"),
                            ComparisonKind::NotExistsOnly => format!("{includes_call} === false"),
                        }
                    } else {
                        match comparison_kind {
                            ComparisonKind::NotExistsOnly => format!("!{includes_call}"),
                            ComparisonKind::ExistsOrUndefined | ComparisonKind::ExistsOnly => {
                                includes_call
                            }
                        }
                    };
                    fixer.replace(fix_span, replacement)
                });
            }
        }
    }
}

fn check_some<'a>(call: &'a CallExpression<'a>, ctx: &LintContext<'a>) {
    let [argument] = call.arguments.as_slice() else { return };
    let Expression::StaticMemberExpression(member) = call.callee.without_parentheses() else {
        return;
    };
    if member.property.name != "some" || call.optional || call.type_arguments.is_some() {
        return;
    }
    let Some(callback) = argument.as_expression() else { return };
    let Some(value) = search_value(callback.without_parentheses(), ctx) else { return };
    if is_nan_value(value, ctx)
        || is_known_non_indexed_receiver(&member.object, ctx)
        || is_const_tuple_without_matching_literal(&member.object, value, ctx)
    {
        return;
    }

    let diagnostic =
        OxcDiagnostic::warn("Prefer `includes()` over `some()` for simple equality checks.")
            .with_label(member.property.span);
    if ctx.has_comments_between(callback.span()) {
        ctx.diagnostic(diagnostic);
        return;
    }
    ctx.diagnostic_with_suggestion(diagnostic, |fixer| {
        let fixer = fixer.for_multifix();
        fixer
            .replace(member.property.span, "includes")
            .extend(fixer.replace_with(callback, value))
            .with_message("Replace the equality check with `includes()`.")
    });
}

fn search_value<'a>(
    callback: &'a Expression<'a>,
    ctx: &LintContext<'a>,
) -> Option<&'a Expression<'a>> {
    let (params, body, expression) = match callback {
        Expression::ArrowFunctionExpression(arrow) if !arrow.r#async => {
            (&arrow.params, arrow.get_function_body(), arrow.get_expression())
        }
        Expression::FunctionExpression(function) if !function.r#async && !function.generator => {
            if function
                .id
                .as_ref()
                .is_some_and(|id| !ctx.scoping().symbol_is_unused(id.symbol_id()))
            {
                return None;
            }
            (&function.params, function.body.as_deref(), None)
        }
        _ => return None,
    };
    let [param] = params.items.as_slice() else { return None };
    if params.rest.is_some() || param.initializer.is_some() {
        return None;
    }
    let BindingPattern::BindingIdentifier(binding) = &param.pattern else { return None };
    let result = expression.or_else(|| {
        let body = body?;
        let [Statement::ReturnStatement(ret)] = body.statements.as_slice() else { return None };
        if !body.directives.is_empty() {
            return None;
        }
        ret.argument.as_ref()
    })?;
    let Expression::BinaryExpression(binary) = result.without_parentheses() else { return None };
    if binary.operator != BinaryOperator::StrictEquality {
        return None;
    }

    let [reference] = ctx.scoping().get_resolved_reference_ids(binding.symbol_id()) else {
        return None;
    };
    let is_parameter = |expr: &Expression| matches!(expr.without_parentheses(), Expression::Identifier(id) if id.reference_id() == *reference);
    let value = if is_parameter(&binary.left) {
        &binary.right
    } else if is_parameter(&binary.right) {
        &binary.left
    } else {
        return None;
    };
    if matches!(callback, Expression::FunctionExpression(_)) {
        let mut scanner = FunctionScopeUse(false);
        scanner.visit_expression(value);
        if scanner.0 {
            return None;
        }
    }
    Some(value)
}

struct FunctionScopeUse(bool);

impl<'a> VisitJs<'a> for FunctionScopeUse {
    fn visit_this_expression(&mut self, _: &ThisExpression) {
        self.0 = true;
    }

    fn visit_identifier_reference(&mut self, id: &IdentifierReference<'a>) {
        self.0 |= id.name == "arguments";
    }

    fn visit_new_target(&mut self, _: &NewTarget) {
        self.0 = true;
    }
}

// `some()` over a `readonly` tuple of literals (`["A1", "A2"] as const`) can
// only be replaced by `.includes()` when the search value is one of the
// literals: the tuple's `includes` parameter is the union of those literal
// types, and any other search value's type may not be assignable. The linter
// has no type information, so only a syntactic match is safe to report.
// eslint-plugin-unicorn skips these with type information instead.
fn is_const_tuple_without_matching_literal<'a>(
    receiver: &Expression<'a>,
    search_value: &Expression<'a>,
    ctx: &LintContext<'a>,
) -> bool {
    let mut expression = receiver.without_parentheses();
    if let Expression::Identifier(identifier) = expression
        && let Some(declaration) = get_declaration_of_variable(identifier, ctx)
        && let AstKind::VariableDeclarator(declarator) = declaration.kind()
        && variable_declaration_kind(declarator, ctx.nodes())
            .is_some_and(VariableDeclarationKind::is_const)
        && let Some(initializer) = &declarator.init
    {
        expression = initializer.without_parentheses();
    }

    while let Expression::TSSatisfiesExpression(satisfies) = expression {
        expression = satisfies.expression.without_parentheses();
    }

    let Expression::TSAsExpression(assertion) = expression else { return false };
    if !assertion.type_annotation.is_const_type_reference() {
        return false;
    }
    let Expression::ArrayExpression(array) = assertion.expression.without_parentheses() else {
        return false;
    };

    let search_value = search_value.without_parentheses();
    array.elements.iter().all(|element| {
        element.as_expression().is_some_and(|element| {
            is_simple_literal(element) && !is_same_literal(element, search_value)
        })
    })
}

fn is_simple_literal(expression: &Expression) -> bool {
    matches!(
        expression,
        Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::StringLiteral(_)
    )
}

fn is_same_literal(a: &Expression, b: &Expression) -> bool {
    match (a, b) {
        (Expression::BooleanLiteral(a), Expression::BooleanLiteral(b)) => a.value == b.value,
        (Expression::NullLiteral(_), Expression::NullLiteral(_)) => true,
        (Expression::NumericLiteral(a), Expression::NumericLiteral(b)) => {
            a.value.total_cmp(&b.value) == std::cmp::Ordering::Equal
        }
        (Expression::BigIntLiteral(a), Expression::BigIntLiteral(b)) => a.raw == b.raw,
        (Expression::StringLiteral(a), Expression::StringLiteral(b)) => a.value == b.value,
        _ => false,
    }
}

fn is_nan_value(value: &Expression, ctx: &LintContext) -> bool {
    let value = value.get_inner_expression();
    match value {
        Expression::Identifier(id) => id.name == "NaN" && ctx.is_reference_to_global_variable(id),
        Expression::BinaryExpression(binary) => {
            binary.operator == BinaryOperator::Division
                && binary.left.without_parentheses().is_number_0()
                && binary.right.without_parentheses().is_number_0()
        }
        _ => value.get_member_expr().is_some_and(|member| {
            member.static_property_name().is_some_and(|name| name == "NaN")
                && matches!(member.object().get_inner_expression(), Expression::Identifier(id)
                    if id.name == "Number" && ctx.is_reference_to_global_variable(id))
        }),
    }
}

fn is_negative_one(expr: &Expression) -> bool {
    if let Expression::UnaryExpression(unary_expr) = expr
        && unary_expr.operator == UnaryOperator::UnaryNegation
    {
        unary_expr.argument.without_parentheses().is_specific_raw_number_literal("1")
    } else {
        false
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        r"str.indexOf('foo') !== -n",
        r"str.indexOf('foo') !== 1",
        r"str.indexOf('foo') === -2",
        r"!str.indexOf('foo') === 1",
        r"!str.indexOf('foo') === -n",
        r"str.includes('foo')",
        r"'foobar'.includes('foo')",
        r"[1,2,3].includes(4)",
        r"null.indexOf('foo') !== 1",
        r"f(0) < 0",
        r"something.indexOf(foo, 0, another) !== -1",
        r"(obj?.indexOf)('x') !== -1;",
        r"((obj?.['indexOf']))('x') === -1;",
        r"(obj?.indexOf)?.('x') >= 0;",
        r"((obj?.indexOf)!)('x') < 0;",
        r"array.some(x => x == value)",
        r"array.some(x => x !== value)",
        r"array.some((x, i) => x === i)",
        r"array.some((x, ...rest) => x === value)",
        r"array.some(({x}) => x === value)",
        r"array.some((x = 1) => x === value)",
        r"array.some(async x => x === value)",
        r"array.some(x => x === x.id)",
        r"array.some(x => x === x)",
        r"array.some(x => other === value)",
        r"array.some(x => { log(); return x === value; })",
        r"array.some(x => x === value, thisArg)",
        r"array.some?.(x => x === value)",
        r"array['some'](x => x === value)",
        r"array.some(x => x === NaN)",
        r"array.some(x => Number.NaN === x)",
        r"array.some(x => x === 0 / 0)",
        r"array.some(function f(x) { return x === f; })",
        r"array.some(function (x) { return x === this.value; })",
        r"array.some(function (x) { return x === arguments[0]; })",
        r"new Set().some(x => x === 1)",
        r"const collection = new Custom(); collection.some(x => x === 1)",
        r"const LEVELS = ['A1', 'A2', 'B1'] as const; function isLevel(value: string) { return LEVELS.some((level) => level === value); }",
        r"const LEVELS = ['A1', 'A2', 'B1'] as const; LEVELS.some((level) => level === otherLevel);",
        r"(['A1', 'A2'] as const).some((level) => level === value);",
        r"const T = [1, 2] as const; T.some((x) => x === n);",
        r"const T = [1, 2] as const; T.some((x) => x === x);",
        r"const LEVELS = ['A1', 'A2'] as const satisfies readonly string[]; LEVELS.some((level) => level === value);",
        r"const LEVELS = ['A1', 'A2', 'B1'] as const; function isLevel(value: string) { return LEVELS.some((level) => value === level); }",
    ];

    let fail = vec![
        r"'foobar'.indexOf('foo') !== -1",
        r"str.indexOf('foo') != -1",
        r"str.indexOf('foo') > -1",
        r"str.indexOf('foo') == -1",
        r"'foobar'.indexOf('foo') >= 0",
        r"[1,2,3].indexOf(4) !== -1",
        r"str.indexOf('foo') < 0",
        r"''.indexOf('foo') < 0",
        r"(a || b).indexOf('foo') === -1",
        r"foo.indexOf(bar, 0) !== -1",
        r"foo.indexOf(bar, 1) !== -1",
        r"foo?.indexOf('x') !== -1",
        r"foo.indexOf?.('x') === -1",
        r"foo?.indexOf?.('x') == -1",
        r"foo?.indexOf('x') > -1",
        r"foo?.indexOf('x') >= 0",
        r"foo?.indexOf('x') < 0",
        r"array.some(x => x === 'foo')",
        r"array.some(x => 'foo' === x)",
        r"array.some(x => { return x === 'foo'; })",
        r"foo.some(x => { return x === 'foo'; })",
        r"array.some(function (item) { return target === item; })",
        r"array?.some(x => x === value)",
        r"array.some(x => x === getValue())",
        r"array.some(x => x === /* keep */ value)",
        r"function f(NaN) { return array.some(x => x === NaN); }",
        r"array.some(x => x === (a, b))",
        r"array.some(x => (x === 1))",
        r"new Uint8Array().some(x => x === 1)",
        r"const LEVELS = ['A1', 'A2'] as const; LEVELS.some((level) => level === 'A1')",
        r"(['A1'] as const).some((level) => level === 'A1')",
    ];

    let fix = vec![
        (r"'foobar'.indexOf('foo') !== -1", r"'foobar'.includes('foo')"),
        (r"str.indexOf('foo') != -1", r"str.includes('foo')"),
        (r"str.indexOf('foo') > -1", r"str.includes('foo')"),
        (r"str.indexOf('foo') == -1", r"!str.includes('foo')"),
        (r"'foobar'.indexOf('foo') >= 0", r"'foobar'.includes('foo')"),
        (r"[1,2,3].indexOf(4) !== -1", r"[1,2,3].includes(4)"),
        (r"str.indexOf('foo') < 0", r"!str.includes('foo')"),
        (r"''.indexOf('foo') < 0", r"!''.includes('foo')"),
        (r"foo.indexOf(bar, 0) !== -1", r"foo.includes(bar, 0)"),
        (r"foo.indexOf(bar, 1) !== -1", r"foo.includes(bar, 1)"),
        (r"foo?.indexOf('x') !== -1", r"foo?.includes('x') !== false"),
        (r"foo.indexOf?.('x') === -1", r"foo.includes?.('x') === false"),
        (r"foo?.indexOf?.('x') == -1", r"foo?.includes?.('x') === false"),
        (r"foo?.indexOf('x') > -1", r"foo?.includes('x') === true"),
        (r"foo?.indexOf('x') >= 0", r"foo?.includes('x') === true"),
        (r"foo?.indexOf('x') < 0", r"foo?.includes('x') === false"),
        (r"(str.indexOf)('foo') !== -1", r"str.includes('foo')"),
        (r"((str['indexOf']))('foo') === -1", r"!str.includes('foo')"),
        (r"(foo.indexOf)?.('x') === -1", r"foo.includes?.('x') === false"),
        (r"array.some(x => x === 'foo')", r"array.includes('foo')"),
        (r"array.some(x => 'foo' === x)", r"array.includes('foo')"),
        (r"array.some(x => { return x === 'foo'; })", r"array.includes('foo')"),
        (r"array.some(function (item) { return target === item; })", r"array.includes(target)"),
        (r"array?.some(x => x === value)", r"array?.includes(value)"),
        (r"array.some(x => x === (a, b))", r"array.includes((a, b))"),
        (r"array.some(x => x === getValue())", r"array.includes(getValue())"),
        (
            r"const LEVELS = ['A1', 'A2'] as const; LEVELS.some((level) => level === 'A1')",
            r"const LEVELS = ['A1', 'A2'] as const; LEVELS.includes('A1')",
        ),
        (r"(['A1'] as const).some((level) => level === 'A1')", r"(['A1'] as const).includes('A1')"),
    ];

    Tester::new(PreferIncludes::NAME, PreferIncludes::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
