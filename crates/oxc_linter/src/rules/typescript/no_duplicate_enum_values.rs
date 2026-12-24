use rustc_hash::FxHashMap;

use oxc_ast::{
    AstKind,
    ast::{Expression, TSEnumMember},
};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::{GetSpan, Span};
use oxc_str::JSStr;

use crate::{
    AstNode,
    context::{ContextHost, LintContext},
    rule::Rule,
};

fn no_duplicate_enum_values_diagnostic(
    first_init_span: Span,
    second_member: &TSEnumMember,
    value: &str,
) -> OxcDiagnostic {
    let second_name = second_member.id.static_name();
    // Unwrap will never panic since violations are only reported for members
    // with initializers.
    let second_init_span = second_member.initializer.as_ref().map(GetSpan::span).unwrap();

    OxcDiagnostic::warn(format!("Duplicate enum value `{value}`"))
        .with_help(format!("Give {} a unique value", second_name.display()))
        .with_labels([
            first_init_span.label(format!("{value} is first used as an initializer here")),
            second_init_span.label("and is re-used here"),
        ])
}

#[derive(Debug, Default, Clone)]
pub struct NoDuplicateEnumValues;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallow duplicate enum member values.
    ///
    /// ### Why is this bad?
    ///
    /// Although TypeScript supports duplicate enum member values, people
    /// usually expect members to have unique values within the same enum.
    /// Duplicate values can lead to bugs that are hard to track down.
    ///
    /// ### Examples
    ///
    /// This rule disallows defining an enum with multiple members initialized
    /// to the same value. Members without initializers will not be checked.
    ///
    /// Example of **incorrect** code:
    /// ```ts
    /// enum E {
    ///     A = 0,
    ///     B = 0,
    /// }
    /// ```
    /// ```ts
    /// enum E {
    ///     A = 'A',
    ///     B = 'A',
    /// }
    /// ```
    ///
    /// Example of **correct** code:
    /// ```ts
    /// enum E {
    ///    A = 0,
    ///    B = 1,
    /// }
    /// ```
    /// ```ts
    /// enum E {
    ///    A = 'A',
    ///    B = 'B',
    /// }
    /// ```
    /// ```ts
    /// enum E {
    ///    A,
    ///    B,
    /// }
    /// ```
    NoDuplicateEnumValues,
    typescript,
    correctness,
    recommended,
    version = "0.0.8",
    short_description = "Disallow duplicate enum member values.",
);

impl Rule for NoDuplicateEnumValues {
    #[expect(clippy::float_cmp)]
    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::TSEnumBody(enum_body) = node.kind() else {
            return;
        };
        let mut seen_number_values: Vec<(f64, Span)> = vec![];
        let mut seen_string_values: FxHashMap<JSStr, Span> = FxHashMap::default();
        for enum_member in &enum_body.members {
            let enum_member = ctx.row_context().read(enum_member);
            let Some(initializer) = &enum_member.initializer else {
                continue;
            };
            let initializer = initializer.without_parentheses();
            let value = match initializer {
                Expression::NumericLiteral(num) => {
                    if let Some((_, old_span)) = seen_number_values
                        .iter()
                        .find(|(v, _)| *v == ctx.row_context().read(num).value)
                    {
                        ctx.diagnostic(no_duplicate_enum_values_diagnostic(
                            *old_span,
                            enum_member,
                            num.raw.as_ref().unwrap().as_str(),
                        ));
                    } else {
                        seen_number_values.push((num.value, num.span));
                    }
                    continue;
                }
                Expression::StringLiteral(string) => string.value,
                Expression::TemplateLiteral(template) => {
                    let Some(value) = template.single_quasi() else { continue };
                    value
                }
                _ => continue,
            };
            if let Some(old_span) = seen_string_values.insert(value, initializer.span()) {
                let display_value = value
                    .as_str()
                    .map_or_else(|| format!("{value:?}"), |value| format!("'{value}'"));
                ctx.diagnostic(no_duplicate_enum_values_diagnostic(
                    old_span,
                    enum_member,
                    &display_value,
                ));
            }
        }
    }

    fn should_run(&self, ctx: &ContextHost) -> bool {
        ctx.source_type().is_typescript()
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        "
            enum E {
              A,
              B,
            }
        ",
        "
            enum E {
              A = 1,
              B,
            }
        ",
        "
            enum E {
              A = 1,
              B = 2,
            }
        ",
        "
            enum E {
              A = -1,
              B = -2,
            }
        ",
        "
            enum E {
              A = +1,
              B = +2,
            }
        ",
        "
            enum E {
              A = +1,
              B = -1,
            }
        ",
        "
            enum E {
              A = 1,
              B = -1,
            }
        ",
        "
            enum E {
              A = -0,
              B = +0,
            }
        ",
        "
            enum E {
              A = -0,
              B = 0,
            }
        ",
        "
            enum E {
              A = 1,
              B = '1',
            }
        ",
        "
            enum E {
              A = -1,
              B = '-1',
            }
        ",
        "
            enum E {
              A = 'A',
              B = 'B',
            }
        ",
        "
            enum E {
              A = 'A',
              B = 'B',
              C,
            }
        ",
        "
            enum E {
              A = 'A',
              B = 'B',
              C = 2,
              D = 1 + 1,
            }
        ",
        "
            enum E {
              A = 3,
              B = 2,
              C,
            }
        ",
        "
            enum E {
              A = 'A',
              B = 'B',
              C = 2,
              D = foo(),
            }
        ",
        "
            enum E {
              A = '',
              B = 0,
            }
        ",
        "
            enum E {
              A = 0,
              B = -0,
              C = NaN,
            }
        ",
        "
            enum E {
              A = NaN,
              B = NaN,
            }
        ",
        "
            enum E {
              A = NaN,
              B = -NaN,
            }
        ",
        "
            enum E {
              A = 'NaN',
              B = NaN,
            }
        ",
        "
            enum E {
              A = -+-0,
              B = +-+0,
            }
        ",
        "
            enum E {
              A = -'',
              B = 0,
            }
        ",
        "
            enum E {
              A = Infinity,
              B = Infinity,
            }
        ",
        "
            const A = 'A';
            enum E {
              A = 'A',
              B = `${A}`,
            }
        ",
    ];

    let fail = vec![
        "
            enum E {
              A = 1,
              B = 1,
            }
        ",
        // "
        //     enum E {
        //       A = -1,
        //       B = -1,
        //     }
        // ",
        // "
        //     enum E {
        //       A = +1,
        //       B = +1,
        //     }
        // ",
        // "
        //     enum E {
        //       A = +0,
        //       B = 0,
        //     }
        // ",
        // "
        //     enum E {
        //       A = -0,
        //       B = -0,
        //     }
        // ",
        // "
        //     enum E {
        //       A = +'0',
        //       B = 0,
        //     }
        // ",
        "
            enum E {
              A = 0x10,
              B = 16,
            }
        ",
        // "
        //     enum E {
        //       A = +'1e2',
        //       B = 100,
        //     }
        // ",
        // "
        //     enum E {
        //       A = +'',
        //       B = 0,
        //     }
        // ",
        // "
        //     enum E {
        //       A = -+1,
        //       B = +-1,
        //     }
        // ",
        // "
        //     enum E {
        //       A = -`0`,
        //       B = -0,
        //     }
        // ",
        "
            enum E {
              A = 'A',
              B = 'A',
            }
        ",
        "
            enum E {
              A = 'A',
              B = 'A',
              C = 1,
              D = 1,
            }
        ",
        "
            enum E {
              A = 'A',
              B = `A`,
            }
        ",
        "
            enum E {
              A = `A`,
              B = `A`,
            }
        ",
        r"
            enum E {
              A = `\u0041`,
              B = 'A',
            }
        ",
        "enum E { A = 1, B = (1) }",
        "enum E { A = (1), B = 1 }",
        "enum E { A = ('a'), B = 'a' }",
        "enum E { A = ((`a`)), B = 'a' }",
    ];

    Tester::new(NoDuplicateEnumValues::NAME, NoDuplicateEnumValues::PLUGIN, pass, fail)
        .test_and_snapshot();
}
