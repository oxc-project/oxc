use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::AstKind;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::AstNode;
use oxc_str::CompactStr;

use crate::{
    context::{ContextHost, LintContext},
    rule::{DefaultRuleConfig, Rule},
    rules::shared::valid_title::{TitleFlags, TitleMatcher, ValidTitleConfig},
};

#[derive(Debug, Default, Clone)]
pub struct ValidTitle(Box<ValidTitleConfig>);

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
struct VitestValidTitleOptions {
    /// Allow identifiers as titles for `describe`, `it`, and `test`.
    allow_arguments: bool,
    /// If `true`, the rule ignores the type of the first argument of `describe` function.
    ignore_type_of_describe_name: bool,
    /// Words that cannot appear in titles. Matches whole words regardless of case.
    disallowed_words: Vec<CompactStr>,
    /// Patterns that titles must match.
    #[schemars(with = "TitleMatcher")]
    must_match: Option<TitleMatcher>,
    /// Patterns that titles must not match.
    #[schemars(with = "TitleMatcher")]
    must_not_match: Option<TitleMatcher>,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Checks that the titles of Vitest blocks are valid.
    ///
    /// Titles must be:
    /// - not empty,
    /// - strings,
    /// - not prefixed with their block name,
    /// - have no leading or trailing spaces.
    ///
    /// ### Why is this bad?
    ///
    /// Titles that are not valid can be misleading and make it harder to understand the purpose of the test.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// describe('', () => {});
    /// it('it adds two numbers', () => {});
    /// test(' adds two numbers ', () => {});
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```javascript
    /// describe('addition', () => {});
    /// it('adds two numbers', () => {});
    /// test('adds two numbers', () => {});
    /// ```
    ValidTitle,
    vitest,
    correctness,
    recommended,
    conditional_fix,
    config = VitestValidTitleOptions,
    version = "0.0.14",
);

impl Rule for ValidTitle {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        let options = DefaultRuleConfig::<VitestValidTitleOptions>::from_value(value)?.into_inner();
        Ok(Self(Box::new(ValidTitleConfig::new(
            TitleFlags {
                ignore_type_of_describe_name: options.ignore_type_of_describe_name,
                allow_arguments: options.allow_arguments,
                ..TitleFlags::default()
            },
            &options.disallowed_words,
            options.must_match,
            options.must_not_match,
        ))))
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(_) = node.kind() else { return };
        ValidTitleConfig::run_rule(&self.0, node, ctx);
    }

    fn should_run(&self, ctx: &ContextHost) -> bool {
        ctx.frameworks().is_test()
    }
}

#[test]
fn test() {
    use crate::tester::{ExpectFixTestCase, Tester};

    assert!(ValidTitle::from_configuration(serde_json::json!([{ "ignoreSpaces": true }])).is_err());
    assert!(
        ValidTitle::from_configuration(serde_json::json!([{ "ignoreTypeOfTestName": true }]))
            .is_err()
    );

    let pass = vec![
        ("describe('the correct way to properly handle all the things', () => {});", None),
        ("test('that all is as it should be', () => {});", None),
        (
            "it('correctly sets the value', () => {});",
            Some(serde_json::json!([
              { "ignoreTypeOfDescribeName": false, "disallowedWords": ["correct"] },
            ])),
        ),
        ("it('correctly sets the value', () => {});", Some(serde_json::json!([]))),
        ("describe('the correct way to properly handle all the things', () => {});", None),
        ("test('that all is as it should be', () => {});", None),
        (
            "it('correctly sets the value', () => {});",
            Some(serde_json::json!([{ "mustMatch": {} }])),
        ),
        (
            "it('should work', () => {});",
            Some(
                serde_json::json!([{ "mustMatch": { "it": ["^should", "Title must start with should"] } }]),
            ),
        ),
        (
            "it('correctly sets the value', () => {});",
            Some(serde_json::json!([{ "mustMatch": " " }])),
        ),
        (
            "it('correctly sets the value', () => {});",
            Some(serde_json::json!([{ "mustMatch": [" "] }])),
        ),
        (
            "it('correctly sets the value #unit', () => {});",
            Some(serde_json::json!([{ "mustMatch": "#(?:unit|integration|e2e)" }])),
        ),
        (
            "it('correctly sets the value', () => {});",
            Some(serde_json::json!([{ "mustMatch": "^[^#]+$|(?:#(?:unit|e2e))" }])),
        ),
        (
            "it('correctly sets the value', () => {});",
            Some(serde_json::json!([{ "mustMatch": { "test": "#(?:unit|integration|e2e)" } }])),
        ),
        (
            "
            describe('things to test', () => {
                describe('unit tests #unit', () => {
                it('is true', () => {
                    expect(true).toBe(true);
                });
                });

                describe('e2e tests #e2e', () => {
                it('is another test #jest4life', () => {});
                });
            });
            ",
            Some(serde_json::json!([{ "mustMatch": { "test": "^[^#]+$|(?:#(?:unit|e2e))" } }])),
        ),
        ("it('is a string', () => {});", None),
        ("it('is' + ' a ' + ' string', () => {});", None),
        ("it(1 + ' + ' + 1, () => {});", None),
        ("test('is a string', () => {});", None),
        ("test('is a string', () => {});", None),
        ("test(`${myFunc} is a string`, () => {});", None),
        ("describe('is a string', () => {});", None),
        ("describe.skip('is a string', () => {});", None),
        ("describe.skip(`${myFunc} is a string`, () => {});", None),
        ("describe('is a string', () => {});", None),
        (
            "describe(String(/.+/), () => {});",
            Some(serde_json::json!([{ "ignoreTypeOfDescribeName": true }])),
        ),
        (
            "describe(myFunction, () => {});",
            Some(serde_json::json!([{ "ignoreTypeOfDescribeName": true }])),
        ),
        (
            "describe(skipFunction, () => {});",
            Some(serde_json::json!([{ "ignoreTypeOfDescribeName": true, "disallowedWords": [] }])),
        ),
        ("describe()", None),
        ("someFn('', function () {})", None),
        ("describe('foo', function () {})", None),
        ("describe('foo', function () { it('bar', function () {}) })", None),
        ("test('foo', function () {})", None),
        ("test.concurrent('foo', function () {})", None),
        ("test(`foo`, function () {})", None),
        ("test.concurrent(`foo`, function () {})", None),
        ("test(`${foo}`, function () {})", None),
        ("test.concurrent(`${foo}`, function () {})", None),
        ("it('foo', function () {})", None),
        ("it.each([])()", None),
        ("it.concurrent('foo', function () {})", None),
        ("describe('foo', function () {})", None),
        ("it('foo', function () {})", None),
        ("test('foo', function () {})", None),
        ("it()", None),
        ("it.concurrent()", None),
        ("describe()", None),
        ("it.each()()", None),
        ("describe('foo', function () {})", None),
        ("describe('foo', function () {})", None),
        ("describe('foo', function () {})", None),
        ("it('foo', function () {})", None),
        ("it.concurrent('foo', function () {})", None),
        ("it('foo', function () {})", None),
        ("it.concurrent('foo', function () {})", None),
        ("it('foo', function () {})", None),
        ("test('foo', function () {})", None),
        ("test.concurrent('foo', function () {})", None),
        ("test('foo', function () {})", None),
        ("test(`foo`, function () {})", None),
        ("someFn('foo', function () {})", None),
        (
            "
                describe('foo', () => {
                it('bar', () => {})
                })
            ",
            None,
        ),
        ("describe('foo', function () {})", None),
        ("describe('foo', function () {})", None),
        ("describe('foo', function () {})", None),
        ("describe(`foo`, function () {})", None),
        ("test('foo', function () {})", None),
        ("test('foo', function () {})", None),
        ("test('foo', function () {})", None),
        ("test(`foo`, function () {})", None),
        ("test('foo test', function () {})", None),
        ("test('foo test', function () {})", None),
        ("it('foo', function () {})", None),
        ("it('foo', function () {})", None),
        ("it('foo', function () {})", None),
        ("it(`foo`, function () {})", None),
        ("it('foos it correctly', function () {})", None),
        (
            "
                describe('foo', () => {
                it('bar', () => {})
                })
            ",
            None,
        ),
        (
            "
                describe('foo', () => {
                it('describes things correctly', () => {})
                })
            ",
            None,
        ),
        // Vitest-specific tests with allowArguments option
        ("it(foo, () => {});", Some(serde_json::json!([{ "allowArguments": true }]))),
        ("describe(bar, () => {});", Some(serde_json::json!([{ "allowArguments": true }]))),
        ("test(baz, () => {});", Some(serde_json::json!([{ "allowArguments": true }]))),
        // Vitest-specific tests with .extend()
        (
            "export const myTest = test.extend({
                archive: []
            })",
            None,
        ),
        ("const localTest = test.extend({})", None),
        (
            "import { it } from 'vitest'

            const test = it.extend({
                fixture: [
                    async ({}, use) => {
                        setup()
                        await use()
                        teardown()
                    },
                    { auto: true }
                ],
            })

            test('foo', () => {})",
            None,
        ),
        // https://github.com/oxc-project/oxc/issues/22268
        ("it(String.raw`foo`, () => {})", None),
        (
            "test('fooobar', () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["foo+bar"] }])),
        ),
        ("test('foo', () => {});", Some(serde_json::json!([{ "disallowedWords": ["foo|bar"] }]))),
        // `String.raw` evaluates the raw quasi, not its cooked value.
        (
            "it(String.raw`\\x69t duplicates`, () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
        ),
        (
            "it(String.raw`\\x73hould run`, () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
        ),
    ];

    let fail = vec![
        (
            "it('addition', () => {});",
            Some(serde_json::json!([
                { "mustNotMatch": { "it": ["^addition$", "Describe the expected result"] } }
            ])),
        ),
        ("const String = { raw: () => 'foo' }; it(String.raw`foo`, () => {})", None),
        (
            "test('the correct way to properly handle all things', () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["correct", "properly", "all"] }])),
        ),
        (
            "describe('the correct way to do things', function () {})",
            Some(serde_json::json!([{ "disallowedWords": ["correct"] }])),
        ),
        (
            "it('has ALL the things', () => {})",
            Some(serde_json::json!([{ "disallowedWords": ["all"] }])),
        ),
        (
            "describe('every single one of them', function () {})",
            Some(serde_json::json!([{ "disallowedWords": ["every"] }])),
        ),
        (
            "describe('Very Descriptive Title Goes Here', function () {})",
            Some(serde_json::json!([{ "disallowedWords": ["descriptive"] }])),
        ),
        (
            "test(`that the value is set properly`, function () {})",
            Some(serde_json::json!([{ "disallowedWords": ["properly"] }])),
        ),
        (
            "test('foo+bar', () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["foo+bar"] }])),
        ),
        (
            "test('foo|bar', () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["foo|bar"] }])),
        ),
        (
            "test('foo[bar', () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["foo[bar"] }])),
        ),
        // https://github.com/oxc-project/oxc/issues/27137
        (
            "it('should do the thing', () => {});",
            Some(
                serde_json::json!([{ "disallowedWords": ["should"], "mustMatch": { "it": "^Then " } }]),
            ),
        ),
        (
            "it('does the thing', () => {});",
            Some(
                serde_json::json!([{ "disallowedWords": ["should"], "mustMatch": { "it": "^Then " } }]),
            ),
        ),
        (
            "it('never matches', () => {});",
            Some(
                serde_json::json!([{ "disallowedWords": ["should"], "mustNotMatch": { "it": "^never" } }]),
            ),
        ),
        (
            "it('derives a thing', () => {});",
            Some(
                serde_json::json!([{ "mustMatch": { "it": ["^should", "Title must start with should"] } }]),
            ),
        ),
        (
            "it('never matches', () => {});",
            Some(
                serde_json::json!([{ "mustNotMatch": { "it": ["^never", "Title must not start with never"] } }]),
            ),
        ),
        (
            "it('derives a thing', () => {});",
            Some(serde_json::json!([{ "mustMatch": { "it": ["^should"] } }])),
        ),
        (
            "it('derives a thing', () => {});",
            Some(serde_json::json!([{ "mustMatch": { "it": ["^should", ""] } }])),
        ),
        (
            "it(' leading space', () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
        ),
        // Escaped whitespace is visible in the evaluated title but cannot be trimmed from source.
        (
            "it('\\u0020works', () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
        ),
        (
            "it('works\\u0020', () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
        ),
        (
            "it(`\\u0020works`, () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
        ),
        (
            "it('it duplicates the prefix', () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
        ),
        (
            "it('it\\u0020duplicates', () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
        ),
        (
            "it('it\\u0020duplicates more', () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
        ),
        (
            "it('it \\u0020duplicates', () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
        ),
        (
            "it(`it\\u0020duplicates`, () => {});",
            Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
        ),
        // TODO: The regex `(?:#(?!unit|e2e))\w+` in those test cases is not valid in Rust
        // (
        //     "
        //         describe('things to test', () => {
        //             describe('unit tests #unit', () => {
        //                 it('is true', () => {
        //                     expect(true).toBe(true);
        //                 });
        //             });

        //             describe('e2e tests #e4e', () => {
        //                 it('is another test #e2e #jest4life', () => {});
        //             });
        //         });
        //     ",
        //     Some(serde_json::json!([
        //         {
        //             "mustNotMatch": r#"(?:#(?!unit|e2e))\w+"#,
        //             "mustMatch": "^[^#]+$|(?:#(?:unit|e2e))",
        //         },
        //     ])),
        // ),
        // (
        //     "
        //         import { describe, describe as context, it as thisTest } from '@jest/globals';

        //         describe('things to test', () => {
        //             context('unit tests #unit', () => {
        //             thisTest('is true', () => {
        //                 expect(true).toBe(true);
        //             });
        //             });

        //             context('e2e tests #e4e', () => {
        //                 thisTest('is another test #e2e #jest4life', () => {});
        //             });
        //         });
        //         ",
        //     Some(
        //         serde_json::json!([ { "mustNotMatch": r#"(?:#(?!unit|e2e))\w+"#, "mustMatch": "^[^#]+$|(?:#(?:unit|e2e))", }, ]),
        //     ),
        // ),
        // (
        //     "
        //         describe('things to test', () => {
        //             describe('unit tests #unit', () => {
        //                 it('is true', () => {
        //                     expect(true).toBe(true);
        //                 });
        //             });

        //             describe('e2e tests #e4e', () => {
        //                 it('is another test #e2e #jest4life', () => {});
        //             });
        //         });
        //     ",
        //     Some(serde_json::json!([
        //       {
        //         "mustNotMatch": [
        //           r#"(?:#(?!unit|e2e))\w+"#,
        //           "Please include '#unit' or '#e2e' in titles",
        //         ],
        //         "mustMatch": [
        //           "^[^#]+$|(?:#(?:unit|e2e))",
        //           "Please include '#unit' or '#e2e' in titles",
        //         ],
        //       },
        //     ])),
        // ),
        // (
        //     "
        //         describe('things to test', () => {
        //             describe('unit tests #unit', () => {
        //                 it('is true', () => {
        //                     expect(true).toBe(true);
        //                 });
        //             });

        //             describe('e2e tests #e4e', () => {
        //                 it('is another test #e2e #jest4life', () => {});
        //             });
        //         });
        //     ",
        //     Some(serde_json::json!([
        //       {
        //         "mustNotMatch": { "describe": [r#"(?:#(?!unit|e2e))\w+"#] },
        //         "mustMatch": { "describe": "^[^#]+$|(?:#(?:unit|e2e))" },
        //       },
        //     ])),
        // ),
        // (
        //     "
        //         describe('things to test', () => {
        //             describe('unit tests #unit', () => {
        //                 it('is true', () => {
        //                     expect(true).toBe(true);
        //                 });
        //             });

        //             describe('e2e tests #e4e', () => {
        //                 it('is another test #e2e #jest4life', () => {});
        //             });
        //         });
        //     ",
        //     Some(serde_json::json!([
        //       {
        //         "mustNotMatch": {
        //           "describe": [
        //             r#"(?:#(?!unit|e2e))\w+"#,
        //             "Please include '#unit' or '#e2e' in describe titles",
        //           ],
        //         },
        //         "mustMatch": { "describe": "^[^#]+$|(?:#(?:unit|e2e))" },
        //       },
        //     ])),
        // ),
        // (
        //     "
        //         describe('things to test', () => {
        //             describe('unit tests #unit', () => {
        //             it('is true', () => {
        //                 expect(true).toBe(true);
        //             });
        //             });

        //             describe('e2e tests #e4e', () => {
        //                 it('is another test #e2e #jest4life', () => {});
        //             });
        //         });
        //     ",
        //     Some(serde_json::json!([
        //       {
        //         "mustNotMatch": { "describe": r#"(?:#(?!unit|e2e))\w+"# },
        //         "mustMatch": { "it": "^[^#]+$|(?:#(?:unit|e2e))" },
        //       },
        //     ])),
        // ),
        // (
        //     "
        //         describe('things to test', () => {
        //             describe('unit tests #unit', () => {
        //             it('is true #jest4life', () => {
        //                 expect(true).toBe(true);
        //             });
        //             });

        //             describe('e2e tests #e4e', () => {
        //             it('is another test #e2e #jest4life', () => {});
        //             });
        //         });
        //     ",
        //     Some(serde_json::json!([
        //       {
        //         "mustNotMatch": {
        //           "describe": [
        //             r#"(?:#(?!unit|e2e))\w+"#,
        //             "Please include '#unit' or '#e2e' in describe titles",
        //           ],
        //         },
        //         "mustMatch": {
        //           "it": [
        //             "^[^#]+$|(?:#(?:unit|e2e))",
        //             "Please include '#unit' or '#e2e' in it titles",
        //           ],
        //         },
        //       },
        //     ])),
        // ),
        (
            "test('the correct way to properly handle all things', () => {});",
            Some(serde_json::json!([{ "mustMatch": "#(?:unit|integration|e2e)" }])),
        ),
        (
            "describe('the test', () => {});",
            Some(serde_json::json!([
              { "mustMatch": { "describe": "#(?:unit|integration|e2e)" } },
            ])),
        ),
        (
            "describe('the test', () => {});",
            Some(serde_json::json!([
              { "mustMatch": { "describe": "#(?:unit|integration|e2e)" } },
            ])),
        ),
        (
            "describe.skip('the test', () => {});",
            Some(serde_json::json!([
              { "mustMatch": { "describe": "#(?:unit|integration|e2e)" } },
            ])),
        ),
        ("it.each([])(1, () => {});", None),
        ("it.skip.each([])(1, () => {});", None),
        ("it.skip.each``(1, () => {});", None),
        ("it(123, () => {});", None),
        ("it.concurrent(123, () => {});", None),
        ("it(1 + 2 + 3, () => {});", None),
        ("it.concurrent(1 + 2 + 3, () => {});", None),
        (
            "test.skip(123, () => {});",
            Some(serde_json::json!([{ "ignoreTypeOfDescribeName": true }])),
        ),
        ("describe(String(/.+/), () => {});", None),
        (
            "describe(myFunction, () => 1);",
            Some(serde_json::json!([{ "ignoreTypeOfDescribeName": false }])),
        ),
        ("describe(myFunction, () => {});", None),
        ("describe(myFunction, () => {});", None),
        ("describe(6, function () {})", None),
        ("describe.skip(123, () => {});", None),
        ("describe('', function () {})", None),
        (
            "
                describe('foo', () => {
                    it('', () => {});
                });
            ",
            None,
        ),
        ("it('', function () {})", None),
        ("it.concurrent('', function () {})", None),
        ("test('', function () {})", None),
        ("test.concurrent('', function () {})", None),
        ("test(``, function () {})", None),
        ("test.concurrent(``, function () {})", None),
        ("describe('', () => {})", None),
        ("it('', () => {})", None),
        ("test('', () => {})", None),
        ("describe(' foo', function () {})", None),
        ("describe.each()(' foo', function () {})", None),
        ("describe.only.each()(' foo', function () {})", None),
        ("describe(' foo foe fum', function () {})", None),
        ("describe('foo foe fum ', function () {})", None),
        ("describe(' foo', function () {})", None),
        ("describe(' foo', function () {})", None),
        ("describe(' foo', function () {})", None),
        ("it(' foo', function () {})", None),
        ("it.concurrent(' foo', function () {})", None),
        ("it(' foo', function () {})", None),
        ("it.skip(' foo', function () {})", None),
        ("it('foo ', function () {})", None),
        ("it.skip('foo ', function () {})", None),
        (
            "
                import { test as testThat } from '@jest/globals';

                testThat('foo works ', () => {});
            ",
            None,
        ),
        ("it(' foo', function () {})", None),
        ("test(' foo', function () {})", None),
        ("test.concurrent(' foo', function () {})", None),
        ("test(` foo`, function () {})", None),
        ("test.concurrent(` foo`, function () {})", None),
        ("test(` foo bar bang`, function () {})", None),
        ("test.concurrent(` foo bar bang`, function () {})", None),
        ("test(` foo bar bang  `, function () {})", None),
        ("test.concurrent(` foo bar bang  `, function () {})", None),
        ("test(' foo', function () {})", None),
        ("test(' foo  ', function () {})", None),
        (
            "
                describe(' foo', () => {
                    it('bar', () => {})
                })
            ",
            None,
        ),
        (
            "
                describe('foo', () => {
                    it(' bar', () => {})
                })
            ",
            None,
        ),
        ("describe('describe foo', function () {})", None),
        ("describe('describe foo', function () {})", None),
        ("describe('describe foo', function () {})", None),
        ("describe('describe foo', function () {})", None),
        ("describe(`describe foo`, function () {})", None),
        ("test('test foo', function () {})", None),
        ("test('test foo', function () {})", None),
        ("test(`test foo`, function () {})", None),
        ("test(`test foo test`, function () {})", None),
        ("it('it foo', function () {})", None),
        ("it('it foo', function () {})", None),
        ("it('it foo', function () {})", None),
        ("it('it foos it correctly', function () {})", None),
        (
            "
                describe('describe foo', () => {
                    it('bar', () => {})
                })
            ",
            None,
        ),
        (
            "
                describe('describe foo', () => {
                    it('describes things correctly', () => {})
                })
            ",
            None,
        ),
        (
            "
                describe('foo', () => {
                    it('it bar', () => {})
                })
            ",
            None,
        ),
        ("it(abc, function () {})", None),
        // Vitest-specific fail test with allowArguments: false
        ("test(bar, () => {});", Some(serde_json::json!([{ "allowArguments": false }]))),
        // https://github.com/oxc-project/oxc/issues/22268
        ("it(Object.raw`foo`, () => {})", None),
        ("it(String.raw(`foo`), () => {})", None),
        // Vitest-specific tests with .extend()
        (
            "import { it } from 'vitest'

            const test = it.extend({
                fixture: [
                    async ({}, use) => {
                        setup()
                        await use()
                        teardown()
                    },
                    { auto: true }
                ],
            })

            test('', () => {})",
            None,
        ),
    ];

    let fix = vec![
        ("describe(' foo', function () {})", "describe('foo', function () {})"),
        ("describe.each()(' foo', function () {})", "describe.each()('foo', function () {})"),
        (
            "describe.only.each()(' foo', function () {})",
            "describe.only.each()('foo', function () {})",
        ),
        ("describe(' foo foe fum', function () {})", "describe('foo foe fum', function () {})"),
        ("describe('foo foe fum ', function () {})", "describe('foo foe fum', function () {})"),
        ("describe(' foo', function () {})", "describe('foo', function () {})"),
        ("describe(' foo', function () {})", "describe('foo', function () {})"),
        ("describe(' foo', function () {})", "describe('foo', function () {})"),
        ("it(' foo', function () {})", "it('foo', function () {})"),
        ("it.concurrent(' foo', function () {})", "it.concurrent('foo', function () {})"),
        ("it(' foo', function () {})", "it('foo', function () {})"),
        ("it.skip(' foo', function () {})", "it.skip('foo', function () {})"),
        ("it('foo ', function () {})", "it('foo', function () {})"),
        ("it.skip('foo ', function () {})", "it.skip('foo', function () {})"),
        (
            "
                import { test as testThat } from '@jest/globals';

                testThat('foo works ', () => {});
            ",
            "
                import { test as testThat } from '@jest/globals';

                testThat('foo works', () => {});
            ",
        ),
        ("it(' foo', function () {})", "it('foo', function () {})"),
        ("test(' foo', function () {})", "test('foo', function () {})"),
        ("test.concurrent(' foo', function () {})", "test.concurrent('foo', function () {})"),
        ("test(` foo`, function () {})", "test(`foo`, function () {})"),
        ("test.concurrent(` foo`, function () {})", "test.concurrent(`foo`, function () {})"),
        ("test(` foo bar bang`, function () {})", "test(`foo bar bang`, function () {})"),
        (
            "test.concurrent(` foo bar bang`, function () {})",
            "test.concurrent(`foo bar bang`, function () {})",
        ),
        ("test(` foo bar bang  `, function () {})", "test(`foo bar bang`, function () {})"),
        (
            "test.concurrent(` foo bar bang  `, function () {})",
            "test.concurrent(`foo bar bang`, function () {})",
        ),
        ("test(' foo', function () {})", "test('foo', function () {})"),
        ("test(' foo  ', function () {})", "test('foo', function () {})"),
        (
            "
                describe(' foo', () => {
                    it('bar', () => {})
                })
            ",
            "
                describe('foo', () => {
                    it('bar', () => {})
                })
            ",
        ),
        (
            "
                describe('foo', () => {
                    it(' bar', () => {})
                })
            ",
            "
                describe('foo', () => {
                    it('bar', () => {})
                })
            ",
        ),
        ("describe('describe foo', function () {})", "describe('foo', function () {})"),
        ("describe('describe foo', function () {})", "describe('foo', function () {})"),
        ("describe('describe foo', function () {})", "describe('foo', function () {})"),
        ("describe('describe foo', function () {})", "describe('foo', function () {})"),
        ("describe(`describe foo`, function () {})", "describe(`foo`, function () {})"),
        ("test('test foo', function () {})", "test('foo', function () {})"),
        ("test('test foo', function () {})", "test('foo', function () {})"),
        ("test(`test foo`, function () {})", "test(`foo`, function () {})"),
        ("test(`test foo test`, function () {})", "test(`foo test`, function () {})"),
        ("it('it foo', function () {})", "it('foo', function () {})"),
        ("it('it foo', function () {})", "it('foo', function () {})"),
        ("it('it foo', function () {})", "it('foo', function () {})"),
        ("it('it foos it correctly', function () {})", "it('foos it correctly', function () {})"),
        (
            "
                describe('describe foo', () => {
                    it('bar', () => {})
                })
            ",
            "
                describe('foo', () => {
                    it('bar', () => {})
                })
            ",
        ),
        (
            "
                describe('describe foo', () => {
                    it('describes things correctly', () => {})
                })
            ",
            "
                describe('foo', () => {
                    it('describes things correctly', () => {})
                })
            ",
        ),
        (
            "
                describe('foo', () => {
                    it('it bar', () => {})
                })
            ",
            "
                describe('foo', () => {
                    it('bar', () => {})
                })
            ",
        ),
        // AccidentalSpace: preserve escape sequences when trimming spaces
        (
            "test('issue #225513: Cmd-Click doesn\\'t work on JSDoc {@link URL|LinkText} format ', () => { assert(true); });",
            "test('issue #225513: Cmd-Click doesn\\'t work on JSDoc {@link URL|LinkText} format', () => { assert(true); });",
        ),
        // DuplicatePrefix: preserve escape sequences when removing prefix
        (
            "test('test that it doesn\\'t break', () => {});",
            "test('that it doesn\\'t break', () => {});",
        ),
    ];

    let fix = fix
        .into_iter()
        .map(Into::into)
        .chain([
            (
                "it(String.raw`it duplicates`, () => {});",
                "it(String.raw`duplicates`, () => {});",
                Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
            )
                .into(),
            (
                "it(String.raw` leading space`, () => {});",
                "it(String.raw`leading space`, () => {});",
                Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
            )
                .into(),
            // Escaped prefix separators must not remove the wrong part of the title.
            (
                "it('it\\u0020duplicates', () => {});",
                "it('it\\u0020duplicates', () => {});",
                Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
            )
                .into(),
            (
                "it('it\\u0020duplicates more', () => {});",
                "it('it\\u0020duplicates more', () => {});",
                Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
            )
                .into(),
            (
                "it('it \\u0020duplicates', () => {});",
                "it('it \\u0020duplicates', () => {});",
                Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
            )
                .into(),
            (
                "it(`it\\u0020duplicates`, () => {});",
                "it(`it\\u0020duplicates`, () => {});",
                Some(serde_json::json!([{ "disallowedWords": ["should"] }])),
            )
                .into(),
        ])
        .collect::<Vec<ExpectFixTestCase>>();

    Tester::new(ValidTitle::NAME, ValidTitle::PLUGIN, pass, fail)
        .with_vitest_plugin(true)
        .expect_fix(fix)
        .test_and_snapshot();
}
