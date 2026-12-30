use oxc_ast::{
    AstKind,
    ast::{Expression, TSEnumMemberName},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;

use crate::{
    AstNode,
    context::{ContextHost, LintContext},
    fixer::RuleFixer,
    rule::Rule,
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
        let AstKind::TSEnumBody(enum_body) = node.kind() else {
            return;
        };

        // The value of the previous member, `None` when it cannot be statically determined.
        let mut previous_value: Option<f64> = None;

        for (index, member) in enum_body.members.iter().enumerate() {
            // The value this member gets when it has no initializer: `0` for the first
            // member, otherwise the previous member's value plus one.
            let implicit_value =
                if index == 0 { Some(0.0) } else { previous_value.map(|value| value + 1.0) };

            if member.initializer.is_none()
                && let TSEnumMemberName::Identifier(i) = &member.id
            {
                let member_name = i.name.as_str();
                let name_span = i.span;
                let fixer = RuleFixer::new(FixKind::Suggestion, ctx);

                // `--fix-suggestions` applies the first suggestion, so it must come first
                // and preserve the member's current value when it is statically known.
                let mut suggestions: Vec<(String, &str)> = Vec::with_capacity(4);
                let mut candidates = Vec::with_capacity(3);
                if let Some(value) = implicit_value {
                    candidates.push((format!("{value}"), "the current value"));
                }
                candidates.push((format!("{index}"), "the enum index"));
                candidates.push((format!("{}", index + 1), "the enum index + 1"));
                for (value, reason) in candidates {
                    if !suggestions.iter().any(|(suggested, _)| suggested == &value) {
                        suggestions.push((value, reason));
                    }
                }

                let mut fixes = suggestions
                    .into_iter()
                    .map(|(value, reason)| {
                        fixer
                            .replace(name_span, format!("{member_name} = {value}"))
                            .with_message(format!("Initialize to `{value}` ({reason})."))
                    })
                    .collect::<Vec<_>>();
                fixes.push(
                    fixer
                        .replace(name_span, format!("{member_name} = '{member_name}'"))
                        .with_message(format!(
                            "Initialize to `'{member_name}'` (the enum member name)."
                        )),
                );

                ctx.diagnostic_with_suggestions(
                    prefer_enum_initializers_diagnostic(member_name, member.span),
                    fixes,
                );
            }

            previous_value = match &member.initializer {
                Some(Expression::NumericLiteral(lit)) => Some(lit.value),
                Some(_) => None,
                None => implicit_value,
            };
        }
    }

    fn should_run(&self, ctx: &ContextHost) -> bool {
        ctx.source_type().is_typescript()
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

    // Each test case provides its suggestions in order: the member's current value
    // (when statically known), the enum index, the enum index + 1, and the member
    // name as string. Duplicate values are skipped. When multiple members are
    // uninitialized, all fixes for the same suggestion index are applied.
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
            "enum Direction { Up = 'Up', Down, }",
            (
                "enum Direction { Up = 'Up', Down = 1, }",
                "enum Direction { Up = 'Up', Down = 2, }",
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
            "enum Direction { Up = 10, Down, }",
            (
                "enum Direction { Up = 10, Down = 11, }",
                "enum Direction { Up = 10, Down = 1, }",
                "enum Direction { Up = 10, Down = 2, }",
                "enum Direction { Up = 10, Down = 'Down', }",
            ),
        )
            .into(),
    ];

    Tester::new(PreferEnumInitializers::NAME, PreferEnumInitializers::PLUGIN, pass, fail)
        .expect_fix(fix)
        .test_and_snapshot();
}
