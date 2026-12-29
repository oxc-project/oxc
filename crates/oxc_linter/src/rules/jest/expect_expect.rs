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
    jest,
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
        self.0.run(node, ctx);
    }

    fn should_run(&self, ctx: &ContextHost) -> bool {
        ctx.frameworks().is_test()
    }
}

#[test]
fn test() {
    use crate::tester::Tester;

    let pass = vec![
        ("it.todo('will test something eventually')", None),
        ("test.todo('will test something eventually')", None),
        ("['x']();", None),
        ("it('should pass', () => expect(true).toBeDefined())", None),
        ("test('should pass', () => expect(true).toBeDefined())", None),
        ("it('should pass', () => somePromise().then(() => expect(true).toBeDefined()))", None),
        ("it('should pass', myTest); function myTest() { expect(true).toBeDefined() }", None),
        (
            "
                const myArrow = () => {
                    expect(true).toBeDefined();
                };

                it('should pass', myArrow);
                test.each([1, 2])('should pass', myArrow);
            ",
            None,
        ),
        (
            "
                const myFn = function () {
                    expect(true).toBeDefined();
                };
                const myTypedArrow = (() => {
                    expect(true).toBeDefined();
                }) as () => void;

                it('should pass', myFn);
                it('should pass', myTypedArrow);
            ",
            None,
        ),
        (
            "test('via function declaration', async () => {
                async function check() {
                    expect(1 + 1).toBe(2);
                }
                await check();
            });",
            None,
        ),
        (
            "
            test('should pass', () => {
                expect(true).toBeDefined();
                foo(true).toBe(true);
            });
            ",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect", "foo"] }])),
        ),
        ("it('should return undefined',() => expectSaga(mySaga).returns());", Some(serde_json::json!([{ "assertFunctionNames": ["expectSaga"] }]))),
        ("test('verifies expect method call', () => expect$(123));", Some(serde_json::json!([{ "assertFunctionNames": ["expect\\$"] }]))),
        ("test('verifies expect method call', () => new Foo().expect(123));", Some(serde_json::json!([{ "assertFunctionNames": ["Foo.expect"] }]))),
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
            test('verifies the function call', () => {
            td.verify(someFunctionCall())
            })
        ",
            Some(serde_json::json!([{ "assertFunctionNames": ["td.verify"] }])),
        ),
        (
            "it('should pass', () => expect(true).toBeDefined())",
            Some(serde_json::json!([
                {
                "assertFunctionNames": "undefined",
                "additionalTestBlockFunctions": "undefined",
                },
            ])),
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
        ("test('should pass *', () => expect404ToBeLoaded());", Some(serde_json::json!([{ "assertFunctionNames": ["expect*"] }]))),
        ("test('should pass *', () => expect.toHaveStatus404());", Some(serde_json::json!([{ "assertFunctionNames": ["expect.**"] }]))),
        ("test('should pass', () => tester.foo().expect(123));", Some(serde_json::json!([{ "assertFunctionNames": ["tester.*.expect"] }]))),
        ("test('should pass **', () => tester.foo().expect(123));", Some(serde_json::json!([{ "assertFunctionNames": ["**"] }]))),
        ("test('should pass *', () => tester.foo().expect(123));", Some(serde_json::json!([{ "assertFunctionNames": ["*"] }]))),
        ("test('should pass', () => tester.foo().expect(123));", Some(serde_json::json!([{ "assertFunctionNames": ["tester.**"] }]))),
        ("test('should pass', () => tester.foo().expect(123));", Some(serde_json::json!([{ "assertFunctionNames": ["tester.*"] }]))),
        ("test('should pass', () => tester.foo().bar().expectIt(456));", Some(serde_json::json!([{ "assertFunctionNames": ["tester.**.expect*"] }]))),
        ("test('should pass', () => request.get().foo().expect(456));", Some(serde_json::json!([{ "assertFunctionNames": ["request.**.expect"] }]))),
        ("test('should pass', () => request.get().foo().expect(456));", Some(serde_json::json!([{ "assertFunctionNames": ["request.**.e*e*t"] }]))),
        (
            "
            import { test } from '@jest/globals';

            test('should pass', () => {
            expect(true).toBeDefined();
            foo(true).toBe(true);
            });
        ",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect", "foo"] }])),
        ),
        (
            "
            import { test as checkThat } from '@jest/globals';

            checkThat('this passes', () => {
            expect(true).toBeDefined();
            foo(true).toBe(true);
            });
        ",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect", "foo"] }])),
        ),
        (
            "
            const { test } = require('@jest/globals');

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
            r#"
            it("should not warn on await expect", async () => {
                const asyncFunction = async () => {
                    throw new Error('nope')
                };
                await expect(asyncFunction()).rejects.toThrow();
            });
            "#,
            None,
        ),
        (
            r"
            it('should not warn on expect in Promise.all', async () => {
                await Promise.all([
                    expect(new Promise((resolve) => { resolve(1); }) ).resolves.toBe(1),
                    expect(new Promise((_, reject) => { reject(new Error('Failed')); })).rejects.toThrowError('Failed'),
                ]);
            });
            ",
            None,
        ),
        (
            r#"
            it("should not warn on await expect", async () => {
                if(true) {
                    const asyncFunction = async () => {
                        throw new Error('nope')
                    };
                    await expect(asyncFunction()).rejects.toThrow();
                }
            });
            "#,
            None,
        ),
        (
            r#"
            it("should not warn on await expect", async () => {
                {
                    const asyncFunction = async () => {
                        throw new Error('nope')
                    };
                    await expect(asyncFunction()).rejects.toThrow();
                }
            });
            "#,
            None,
        ),
        ("it('test', async () => { const array = [1]; for (const element of array) { expect(element).toBe(1); } });", None),
        (r"it('msg', async () => { const r = foo(); return expect(r).rejects.toThrow(); });", None),
        (
            r#"
            test("waits for the message", () =>
                new Promise((resolve) => {
                    listen({
                        onMessage(message) {
                            expect(message).toBe("hi");
                            resolve();
                        },
                    });
                }));
            "#,
            None,
        ),
        (
            r#"
            test("passes with assertion in object method shorthand", () => {
                listen({ onMessage(message) { expect(message).toBe("hi"); } });
            });
            "#,
            None,
        ),
        (
            r#"
            test("passes with assertion in function expression property", () => {
                listen({ onMessage: function (message) { expect(message).toBe("hi"); } });
            });
            "#,
            None,
        ),
        (
            r#"
            test("passes with assertion in class method", () => {
                class C {
                    handle(message) {
                        expect(message).toBe("hi");
                    }
                }
                new C().handle("hi");
            });
            "#,
            None,
        ),
    ];

    let fail = vec![
        ("it(\"should fail\", () => {});", None),
        ("it(\"should fail\", myTest); function myTest() {}", None),
        ("const myArrow = () => {}; it(\"should fail\", myArrow);", None),
        ("const myFn = function () {}; it(\"should fail\", myFn);", None),
        ("test(\"should fail\", () => {});", None),
        ("test.skip(\"should fail\", () => {});", None),
        (
            "afterEach(() => {});",
            Some(serde_json::json!([{ "additionalTestBlockFunctions": ["afterEach"] }])),
        ),
        // TODO: is this case usual? not support this now, which need visit all call expression and get it's node name
        // (
        //     "
        // 	theoretically('the number {input} is correctly translated to string', theories, theory => {
        // 	const output = NumberToLongString(theory.input);
        // 	})
        // ",
        //     Some(serde_json::json!([{ "additionalTestBlockFunctions": ["theoretically"] }])),
        // ),
        (r#"it("should fail", () => { somePromise.then(() => {}); });"#, None),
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
        (r#"it("should fail with implicit defaults",() => expectSaga(mySaga).returns());"#, None),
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
            import { test as checkThat } from '@jest/globals';

            checkThat('this passes', () => {
            // ...
            });
        ",
            Some(serde_json::json!([{ "assertFunctionNames": ["expect", "foo"] }])),
        ),
        (
            "
            import { test as checkThat } from '@jest/globals';

            checkThat.skip('this passes', () => {
            // ...
            });
        ",
            None,
        ),
        (
            r#"
            it("should warn on non-assert await expression", async () => {
                const asyncFunction = async () => {
                    throw new Error('nope')
                };
                await foo(asyncFunction()).rejects.toThrow();
            });
            "#,
            None,
        ),
        (
            r#"
            test("event emitters bound to CLS context", function(t) {
                t.test("emitter with newListener that removes handler", function(t) {
                    ee.on("newListener", function handler(event: any) {
                        this.removeListener("newListener", handler);
                    });
                });
            });
            "#,
            None,
        ),
    ];

    Tester::new(ExpectExpect::NAME, ExpectExpect::PLUGIN, pass, fail)
        .with_jest_plugin(true)
        .test_and_snapshot();
}

#[test]
fn invalid_assert_function_pattern_errors_in_from_configuration() {
    let invalid = serde_json::json!([{ "assertFunctionNames": ["["] }]);
    assert!(ExpectExpect::from_configuration(invalid).is_err());
}
