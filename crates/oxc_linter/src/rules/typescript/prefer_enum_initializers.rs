use oxc_ast::{
    AstKind,
    ast::{Expression, TSEnumMemberName},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;
use oxc_syntax::{number::ToJsString, operator::UnaryOperator};

use crate::{
    AstNode,
    context::{ContextHost, LintContext},
    fixer::RuleFixer,
    rule::Rule,
    utils::has_ambient_typescript_ancestor,
};

fn prefer_enum_initializers_diagnostic(member_name: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!(
        "The value of the member {member_name:?} should be explicitly defined."
    ))
    .with_help(format!(
        "Using default numerical values for enum members can cause bugs later on if the enum is modified. Instead give {member_name:?} an explicit initializer (for example `= 0` or `= '{member_name}'`)."
    ))
    .with_note(
        "TypeScript computes uninitialized enum members as numbers: the first one defaults \
         to `0`, and each following uninitialized member is the previous numeric value plus `1`.",
    )
    .with_label(span)
}

#[derive(Debug, Default, Clone)]
pub struct PreferEnumInitializers;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Require each enum member value to be explicitly initialized.
    ///
    /// ### Why is this bad?
    ///
    /// In projects where the value of `enum` members are important, allowing implicit values for enums can cause bugs if enums are modified over time.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```typescript
    /// // wrong, the value of `Close` is not constant
    /// enum Status {
    ///  Open = 1,
    ///  Close,
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```typescript
    /// enum Status {
    ///  Open = 1,
    ///  Close = 2,
    /// }
    /// ```
    PreferEnumInitializers,
    typescript,
    pedantic,
    suggestion,
    version = "0.3.2",
    short_description = "Require each enum member value to be explicitly initialized.",
);

impl Rule for PreferEnumInitializers {
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::TSEnumDeclaration(decl) = node.kind() else {
            return;
        };

        let auto_increment = decl.r#const
            || !(decl.declare
                || ctx.source_type().is_typescript_definition()
                || has_ambient_typescript_ancestor(node.id(), ctx.nodes()));
        let mut previous = Some(-1.0);
        for (index, member) in decl.body.members.iter().enumerate() {
            if let Some(initializer) = &member.initializer {
                previous = numeric_initializer(initializer);
                continue;
            }

            previous = previous.map(|value| value + 1.0);
            let TSEnumMemberName::Identifier(id) = &member.id else {
                continue;
            };
            let member_name = id.name.as_str();
            let diagnostic = prefer_enum_initializers_diagnostic(member_name, member.span);
            let Some(value) = previous.filter(|value| auto_increment && value.is_finite()) else {
                ctx.diagnostic(diagnostic);
                continue;
            };

            #[expect(clippy::float_cmp, clippy::cast_precision_loss)]
            let (alternative, description) = if value == index as f64 {
                (index + 1, "the enum index + 1")
            } else {
                (index, "the enum index")
            };
            let value = value.to_js_compact_str();
            let fixer = RuleFixer::new(FixKind::Suggestion, ctx);
            ctx.diagnostic_with_suggestions(
                diagnostic,
                [
                    fixer
                        .replace(id.span, format!("{member_name} = {value}"))
                        .with_message(format!("Initialize to `{value}` (the implicit value).")),
                    fixer
                        .replace(id.span, format!("{member_name} = {alternative}"))
                        .with_message(format!("Initialize to `{alternative}` ({description}).")),
                    fixer
                        .replace(id.span, format!("{member_name} = '{member_name}'"))
                        .with_message(format!(
                            "Initialize to `'{member_name}'` (the enum member name)."
                        )),
                ],
            );
        }
    }

    fn should_run(&self, ctx: &ContextHost) -> bool {
        ctx.source_type().is_typescript()
    }
}

fn numeric_initializer(expr: &Expression<'_>) -> Option<f64> {
    match expr.without_parentheses() {
        Expression::NumericLiteral(number) => Some(number.value),
        Expression::UnaryExpression(unary) => {
            let Expression::NumericLiteral(number) = unary.argument.without_parentheses() else {
                return None;
            };
            match unary.operator {
                UnaryOperator::UnaryNegation => Some(-number.value),
                UnaryOperator::UnaryPlus => Some(number.value),
                _ => None,
            }
        }
        _ => None,
    }
}

#[test]
fn test() {
    use crate::tester::{ExpectFixTestCase, Tester};

    let pass = vec![
        "
            enum Direction {}
                ",
        "
            enum Direction {
              Up = 1,
            }
                ",
        "
            enum Direction {
              Up = 1,
              Down = 2,
            }
                ",
        "
            enum Direction {
              Up = 'Up',
              Down = 'Down',
            }
                ",
    ];

    let fail = vec![
        "
            enum Direction {
              Up,
            }
                  ",
        "
            enum Direction {
              Up,
              Down,
            }
                  ",
        "
            enum Direction {
              Up = 'Up',
              Down,
            }
                  ",
        "
            enum Direction {
              Up,
              Down = 'Down',
            }
                  ",
    ];

    let fix: Vec<ExpectFixTestCase> = vec![
        (
            "enum Direction { Up, }",
            (
                "enum Direction { Up = 0, }",
                "enum Direction { Up = 1, }",
                "enum Direction { Up = 'Up', }",
            ),
        )
            .into(),
        (
            "enum Direction { Up, Down, }",
            (
                "enum Direction { Up = 0, Down = 1, }",
                "enum Direction { Up = 1, Down = 2, }",
                "enum Direction { Up = 'Up', Down = 'Down', }",
            ),
        )
            .into(),
        (
            "enum Direction { Up, Down = 'Down', }",
            (
                "enum Direction { Up = 0, Down = 'Down', }",
                "enum Direction { Up = 1, Down = 'Down', }",
                "enum Direction { Up = 'Up', Down = 'Down', }",
            ),
        )
            .into(),
        (
            "enum Status { Open = 1, Close, }",
            (
                "enum Status { Open = 1, Close = 2, }",
                "enum Status { Open = 1, Close = 1, }",
                "enum Status { Open = 1, Close = 'Close', }",
            ),
        )
            .into(),
        (
            "enum E { A = -3, B, C, D = 0x10, E }",
            "enum E { A = -3, B = -2, C = -1, D = 0x10, E = 17 }",
        )
            .into(),
        ("enum E { A = getValue(), B, C = 5, D }", "enum E { A = getValue(), B, C = 5, D = 6 }")
            .into(),
        ("enum E { A = 'A', B, C = 5, D }", "enum E { A = 'A', B, C = 5, D = 6 }").into(),
        ("declare enum A { X } enum B { Y }", "declare enum A { X } enum B { Y = 0 }").into(),
    ];

    Tester::new(PreferEnumInitializers::NAME, PreferEnumInitializers::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
