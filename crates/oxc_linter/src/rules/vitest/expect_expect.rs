use oxc_ast::AstKind;
use oxc_macros::declare_oxc_lint;
use oxc_semantic::AstNode;

use crate::{
    context::{ContextHost, LintContext},
    rule::Rule,
    rules::shared::expect_expect::{DOCUMENTATION, ExpectExpectConfig, SHORT_DESCRIPTION},
};

#[derive(Debug, Default, Clone)]
pub struct ExpectExpect(Box<ExpectExpectConfig>);

declare_oxc_lint!(
    ExpectExpect,
    vitest,
    correctness,
    recommended,
    config = ExpectExpectConfig,
    docs = DOCUMENTATION,
    version = "0.0.12",
    short_description = SHORT_DESCRIPTION,
);

impl Rule for ExpectExpect {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        ExpectExpectConfig::from_configuration(&value).map(|config| Self(Box::new(config)))
    }

    fn run<'a>(&self, node: &AstNode<'a>, ctx: &LintContext<'a>) {
        let AstKind::CallExpression(_) = node.kind() else { return };
        self.0.run_vitest(node, ctx);
    }

    fn should_run(&self, ctx: &ContextHost) -> bool {
        ctx.frameworks().is_test()
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        (
            "
                import { test } from 'vitest';
                test.skip(\"skipped test\", () => {})
            ",
            None,
        ),
        ("it.todo(\"will test something eventually\")", None),
        ("test.todo(\"will test something eventually\")", None),
        ("['x']();", None),
        ("it(\"should pass\", () => expect(true).toBeDefined())", None),
        ("test(\"should pass\", () => expect(true).toBeDefined())", None),
        ("it(\"should pass\", () => somePromise().then(() => expect(true).toBeDefined()))", None),
        ("it(\"should pass\", myTest); function myTest() { expect(true).toBeDefined() }", None),
        (
            "
                const myArrow = (n) => {
                    expect(n).toBeGreaterThan(0);
                };

                test.for([1, 2])(\"should pass\", myArrow);
                test.each([1, 2])(\"should pass\", myArrow);
                test(\"should pass\", myArrow);
            ",
            None,
        ),
        (
            "
                const myFn = function (n: number) {
                    expect(n).toBeGreaterThan(0);
                };
                const myTypedArrow = ((n: number) => {
                    expect(n).toBeGreaterThan(0);
                }) as (n: number) => void;

                test.for([1, 2])(\"should pass\", myFn);
                test.for([1, 2])(\"should pass\", myTypedArrow);
            ",
            None,
        ),
        (
            "
                test('should pass', () => {
                    expect(true).toBeDefined();
                    foo(true).toBe(true);
                });
            ",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect", "foo"] }]))
        ),
        (
            "
                import { bench } from 'vitest'

                bench('normal sorting', () => {
                    const x = [1, 5, 4, 2, 3]
                    x.sort((a, b) => {
                        return a - b
                    })
                }, { time: 1000 })
            ",
            None,
        ),
        (
            "it(\"should return undefined\", () => expectSaga(mySaga).returns());",
            Some(serde_json::json!([{ "assertFunctionNames": ["expectSaga"] }])),
        ),
        (
            "test('verifies expect method call', () => expect$(123));",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect\\$"] }])),
        ),
        (
            "test('verifies expect method call', () => new Foo().expect(123));",
            Some(serde_json::json!([{ "assertFunctionNames": ["Foo.expect"] }])),
        ),
        (
            "
                test('verifies deep expect method call', () => {
                    tester.foo().expect(123);
                });
            ",
            Some(serde_json::json!([{ "assertFunctionNames": ["tester.foo.expect"] }])),
        ),
        (
            "
                    test('verifies chained expect method call', () => {
                        tester
                            .foo()
                            .bar()
                            .expect(456);
                    });
            ",
            Some(serde_json::json!([{ "assertFunctionNames": ["tester.foo.bar.expect"] }])),
        ),
        (
            "
                test(\"verifies the function call\", () => {
                    td.verify(someFunctionCall())
                })
            ",
            Some(serde_json::json!([{ "assertFunctionNames": ["td.verify"] }])),
        ),
        (
            "it(\"should pass\", () => expect(true).toBeDefined())",
            Some(serde_json::json!([{
                "assertFunctionNames": "undefined",
                "additionalTestBlockFunctions": "undefined",
            }])),
        ),
        (
            "
                theoretically('the number {input} is correctly translated to string', theories, theory => {
                    const output = NumberToLongString(theory.input);
                    expect(output).toBe(theory.expected);
                })
            ",
            Some(serde_json::json!([{ "additionalTestBlockFunctions": ["theoretically"] }])),
        ),
        (
            "test('should pass *', () => expect404ToBeLoaded());",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect*"] }])),
        ),
        (
            "test('should pass *', () => expect.toHaveStatus404());",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect.**"] }])),
        ),
        (
            "test('should pass', () => tester.foo().expect(123));",
            Some(serde_json::json!([{ "assertFunctionNames": ["tester.*.expect"] }])),
        ),
        (
            "test('should pass **', () => tester.foo().expect(123));",
            Some(serde_json::json!([{ "assertFunctionNames": ["**"] }])),
        ),
        (
            "test('should pass *', () => tester.foo().expect(123));",
            Some(serde_json::json!([{ "assertFunctionNames": ["*"] }])),
        ),
        (
            "test('should pass', () => tester.foo().expect(123));",
            Some(serde_json::json!([{ "assertFunctionNames": ["tester.**"] }])),
        ),
        (
            "test('should pass', () => tester.foo().expect(123));",
            Some(serde_json::json!([{ "assertFunctionNames": ["tester.*"] }])),
        ),
        (
            "test('should pass', () => tester.foo().bar().expectIt(456));",
            Some(serde_json::json!([{ "assertFunctionNames": ["tester.**.expect*"] }])),
        ),
        (
            "test('should pass', () => request.get().foo().expect(456));",
            Some(serde_json::json!([{ "assertFunctionNames": ["request.**.expect"] }])),
        ),
        (
            "test('should pass', () => request.get().foo().expect(456));",
            Some(serde_json::json!([{ "assertFunctionNames": ["request.**.e*e*t"] }])),
        ),
        (
            "
                import { test } from 'vitest';

                test('should pass', () => {
                    expect(true).toBeDefined();
                    foo(true).toBe(true);
                });
            ",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect", "foo"] }])),
        ),
        (
            "
                import { test as checkThat } from 'vitest';

                checkThat('this passes', () => {
                    expect(true).toBeDefined();
                    foo(true).toBe(true);
                });
            ",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect", "foo"] }])),
        ),
        (
            "
                const { test } = require('vitest');

                test('verifies chained expect method call', () => {
                    tester
                    .foo()
                    .bar()
                    .expect(456);
                });
            ",
            Some(serde_json::json!([{ "assertFunctionNames": ["tester.foo.bar.expect"] }])),
        ),
        (
            "
                it(\"should pass with 'typecheck' enabled\", () => {
                    expectTypeOf({ a: 1 }).toEqualTypeOf<{ a: number }>()
                });
            ",
            None
        ),
        (
            "
                import { assert, it } from 'vitest';

                it('test', () => {
                    assert.throws(() => {
                        throw Error('Invalid value');
                    });
                });
            ",
            Some(serde_json::json!([{ "assertFunctionNames": ["assert"] }])),
        ),
        (
            "
                import { expectTypeOf } from 'vitest'

                expectTypeOf({ a: 1 }).toEqualTypeOf<{ a: number }>()
            ",
            Some(serde_json::json!([{ "assertFunctionNames": ["expectTypeOf"] }])),
        ),
        (
            "
                import { assertType } from 'vitest'

                function concat(a: string, b: string): string
                function concat(a: number, b: number): number
                function concat(a: string | number, b: string | number): string | number

                assertType<string>(concat('a', 'b'))
                assertType<number>(concat(1, 2))
                // @ts-expect-error wrong types
                assertType(concat('a', 2))
            ",
            Some(serde_json::json!([{ "assertFunctionNames": ["assertType"] }])),
        ),
        (
            "import {describe, expect, test} from 'vitest';

                describe('example', () => {
                  const it = test.extend<{ result: number }>({
                    result: async ({}, use) => {
                      await use(42);
                    },
                  });

                  it('works', ({ result }) => {
                    expect(result).toBe(42);
                  });
                });

                ",
            None,
        ),
        ("import { test } from 'vitest'; test('sum', async ({ bench }) => { await bench.compare(bench('reduce', () => [1, 2, 3].reduce((a, b) => a + b, 0)), bench('loop', () => {})); });", None),
        ("test('sum', async ({ bench: measure }) => { await measure('sum', () => {}).run(); });", None),
        ("test('sum', async (ctx) => { await ctx.bench('sum', () => {}).run(); });", None),
        ("test('sum', function ({ bench }) { bench('sum', () => {}); });", None),
        ("test('compare', ({ bench }) => bench.compare(...cases));", None),
        ("test('computed', (ctx) => ctx['bench']('sum', () => {}));", None),
        ("test('named', benchmark); function benchmark({ bench }) { bench('sum', () => {}); }", None),
        ("const benchmark = ({ bench }) => { bench('sum', () => {}); }; test('named', benchmark);", None),
        ("const benchmark = function ({ bench }) { bench('sum', () => {}); }; test('named', benchmark);", None),
        (
            "
                test('waits for the message', () =>
                    new Promise((resolve) => {
                        listen({
                            onMessage(message) {
                                expect(message).toBe('hi');
                                resolve();
                            },
                        });
                    }));
            ",
            None,
        ),
        (
            "
                test('passes with assertion in object method shorthand', () => {
                    listen({ onMessage(message) { expect(message).toBe('hi'); } });
                });
            ",
            None,
        ),
        (
            "
                test('passes with assertion in function expression property', () => {
                    listen({ onMessage: function (message) { expect(message).toBe('hi'); } });
                });
            ",
            None,
        ),
        (
            "
                test('passes with assertion in class method', () => {
                    class C {
                        handle(message) {
                            expect(message).toBe('hi');
                        }
                    }
                    new C().handle('hi');
                });
            ",
            None,
        ),
    ];

    let fail = vec![
        ("test.each([{ bench: () => {} }])('row', ({ bench }) => { bench(); });", None),
        ("test('unused', ({ bench }) => {});", None),
        ("test('unrelated', () => bench('sum', () => {}));", None),
        (
            "test('shadowed', ({ bench }) => { function other(bench) { bench('x', () => {}); } other(() => {}); });",
            None,
        ),
        (
            "test('shadowed context', (ctx) => { function other(ctx) { ctx.bench('x', () => {}); } other({}); });",
            None,
        ),
        ("it(\"should fail\", () => {});", None),
        ("it(\"should fail\", myTest); function myTest() {}", None),
        ("const myArrow = () => {}; test(\"should fail\", myArrow);", None),
        ("const myFn = function () {}; test(\"should fail\", myFn);", None),
        ("test(\"should fail\", () => {});", None),
        (
            "afterEach(() => {});",
            Some(serde_json::json!([{ "additionalTestBlockFunctions": ["afterEach"] }])),
        ),
        // Todo: currently it's not support
        // (
        //     "
        //         theoretically('the number {input} is correctly translated to string', theories, theory => {
        //             const output = NumberToLongString(theory.input);
        //         })
        //     ",
        //     Some(serde_json::json!([{ "additionalTestBlockFunctions": ["theoretically"] }])),
        // ),
        ("it(\"should fail\", () => { somePromise.then(() => {}); });", None),
        (
            "test(\"should fail\", () => { foo(true).toBe(true); })",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect"] }])),
        ),
        (
            "it(\"should also fail\",() => expectSaga(mySaga).returns());",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect"] }])),
        ),
        (
            "test('should fail', () => request.get().foo().expect(456));",
            Some(serde_json::json!([{ "assertFunctionNames": ["request.*.expect"] }])),
        ),
        (
            "test('should fail', () => request.get().foo().bar().expect(456));",
            Some(serde_json::json!([{ "assertFunctionNames": ["request.foo**.expect"] }])),
        ),
        (
            "test('should fail with implicit defaults', () => request.post().send().expect(457));",
            None,
        ),
        (
            "test('should fail with explicit defaults', () => request.put().send().expect(458));",
            Some(serde_json::json!([{
                "assertFunctionNames": ["expect", "expectTypeOf", "assert", "assertType"],
            }])),
        ),
        (
            "test('should fail', () => tester.request(123));",
            Some(serde_json::json!([{ "assertFunctionNames": ["request.*"] }])),
        ),
        (
            "test('should fail', () => request(123));",
            Some(serde_json::json!([{ "assertFunctionNames": ["request.*"] }])),
        ),
        (
            "test('should fail', () => request(123));",
            Some(serde_json::json!([{ "assertFunctionNames": ["request.**"] }])),
        ),
        (
            "
                import { test as checkThat } from 'vitest';

                checkThat('this passes', () => {
                    // ...
                });
            ",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect", "foo"] }])),
        ),
        // Todo: currently we couldn't support ignore the typecheck option.
        // (
        //     "
        //         it(\"should fail without 'typecheck' enabled\", () => {
        //             expectTypeOf({ a: 1 }).toEqualTypeOf<{ a: number }>()
        //         });
        //     ",
        //     None,
        // ),
    ];

    Tester::new(ExpectExpect::NAME, ExpectExpect::PLUGIN, pass, fail)
        .with_vitest_plugin(true)
        .test_and_snapshot();

    Tester::new(
        ExpectExpect::NAME,
        ExpectExpect::PLUGIN,
        vec![(
            "
                it(\"should work\", () => {
                    expectTypeOf({ a: 1 }).toEqualTypeOf<{ a: number }>();
                });
            ",
            None,
        )],
        Vec::new(),
    )
    .with_jest_plugin(true)
    .test();
}

#[test]
fn invalid_assert_function_pattern_errors_in_from_configuration() {
    let invalid = serde_json::json!([{ "assertFunctionNames": ["["] }]);
    assert!(ExpectExpect::from_configuration(invalid).is_err());
}
