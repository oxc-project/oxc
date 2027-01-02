//! Test cases created by oxc maintainers

use std::path::PathBuf;

use serde_json::json;

use super::NoUnusedVars;
use crate::{FixKind, RuleMeta as _, tester::Tester};

// uncomment to only run a single test. useful for step-through debugging.
#[test]
fn test_debug() {
    let pass = vec![
        (
            "const [ a, _b, c ] = items;
			console.log(a+c);",
            Some(serde_json::json!([{ "destructuredArrayIgnorePattern": "^_" }])),
        ), // { "ecmaVersion": 6 },
    ];
    let fail = vec![];
    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .test();
}

#[test]
fn test_vars_simple() {
    let pass = vec![
        ("let a = 1; console.log(a)", None),
        ("let a = 1; new Foo(a)", None),
        ("let a = 1; let b = a + 1; console.log(b)", None),
        ("let a = 1; if (true) { console.log(a) }", None),
        ("let _a = 1", Some(json!([{ "varsIgnorePattern": "^_" }]))),
        ("const { foo: _foo, baz } = obj; f(baz);", Some(json!([{ "varsIgnorePattern": "^_" }]))),
        (
            r"export const rendered = marked(markdown, {
                  renderer: new (class CustomRenderer extends Renderer {})(),
              });",
            None,
        ),
        // https://github.com/oxc-project/oxc/issues/5391
        (
            "
            import styled from 'styled-components';

            import { Prose, ProseProps } from './prose';

            interface Props extends ProseProps {
              density?: number;
            }

            export const HandMarkedPaperBallotProse = styled(Prose)<Props>`
            line-height: ${({ density }) => (density !== 0 ? '1.1' : '1.3')};
            `;
            ",
            None,
        ),
        (
            "
                const a = 0
                obj[a]++;
                obj[a] += 1;
            ",
            None,
        ),
        (
            "
                const obj = 0
                obj.a++;
                obj.a += 1;
                obj.b.c++;
            ",
            None,
        ),
        ("console.log(function a() {} ? b : c)", None),
        ("console.log(a ? function b() {} : c)", None),
        ("console.log(a ? b : function c() {})", None),
        ("cb => (cb(), 0)", None),
        // `vars: local` skips the global scope of a script
        (
            "var unused = 1; let unusedLet; function unusedFn() {} class UnusedClass {}",
            Some(json!([{ "vars": "local" }])),
        ),
    ];
    let fail = vec![
        ("let a = 1", None),
        // the root scope of a module is not global
        ("var unused = 1; export {};", Some(json!([{ "vars": "local" }]))),
        ("let unused;", Some(json!([{ "varsIgnorePattern": "" }]))),
        ("let a: number = 1", None),
        ("let a = 1; a = 2", None),
        (
            "let _a = 1; console.log(_a)",
            Some(json!([{ "varsIgnorePattern": "^_", "reportUsedIgnorePattern": true }])),
        ),
        ("const { foo: fooBar, baz } = obj; f(baz);", None),
        ("let _a = 1", Some(json!([{ "argsIgnorePattern": "^_" }]))),
        ("for (using x of y) console.log(); x()", None),
    ];

    let fix = vec![
        // unused vars should be removed
        ("let a = 1;", "", None, FixKind::DangerousSuggestion),
        // FIXME: b should be deleted as well.
        ("let a = 1, b = 2;", "let b = 2;", None, FixKind::DangerousSuggestion),
        (
            "let a = 1; let b = 2; console.log(a);",
            "let a = 1;  console.log(a);",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "let a = 1; let b = 2; console.log(b);",
            " let b = 2; console.log(b);",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "let a = 1, b = 2; console.log(b);",
            "let b = 2; console.log(b);",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "let a = 1, b = 2; console.log(a);",
            "let a = 1; console.log(a);",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "let a = 1, b = 2, c = 3; console.log(a + c);",
            "let a = 1, c = 3; console.log(a + c);",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "let a = 1, b = 2, c = 3; console.log(b + c);",
            "let b = 2, c = 3; console.log(b + c);",
            None,
            FixKind::DangerousSuggestion,
        ),
        // vars initialized to `await` are not removed
        ("const x = await foo();", "const x = await foo();", None, FixKind::DangerousSuggestion),
        (
            "const x = (await foo()) as unknown as MyType",
            "const x = (await foo()) as unknown as MyType",
            None,
            FixKind::DangerousSuggestion,
        ),
        // vars with references get renamed
        ("let x = 1; x = 2;", "let _x = 1; _x = 2;", None, FixKind::DangerousFix),
        (
            "let a = 1; a = 2; a = 3;",
            "let _a = 1; _a = 2; _a = 3;",
            Some(json!([{ "varsIgnorePattern": "^_" }])),
            FixKind::DangerousFix,
        ),
        (
            "let x = 1; x = 2;",
            "let x = 1; x = 2;",
            Some(json!( [{ "varsIgnorePattern": "^tooCompli[cated]" }] )),
            FixKind::DangerousFix,
        ),
        // type annotations do not get clobbered
        ("let x: number = 1; x = 2;", "let _x: number = 1; _x = 2;", None, FixKind::DangerousFix),
        // statement bodies are replaced with an empty statement
        ("if (true) var a = 1;", "if (true) ;", None, FixKind::DangerousSuggestion),
        ("if (x) f(); else var a = 1;", "if (x) f(); else ;", None, FixKind::DangerousSuggestion),
        ("while (x) var a = 1;", "while (x) ;", None, FixKind::DangerousSuggestion),
        ("for (;;) var a = 1;", "for (;;) ;", None, FixKind::DangerousSuggestion),
        ("label: var a = 1;", "label: ;", None, FixKind::DangerousSuggestion),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .expect_fix(fix)
        .with_snapshot_suffix("oxc-vars-simple")
        .test_and_snapshot();
}

#[test]
fn test_vars_self_use() {
    let pass = vec![
        "
        function foo() {
            let bar = 0;
            return bar++;
        }
        foo();
        ",
        "
        let cancel = () => {}
        export function close() { cancel = cancel?.() }
        ",
        "
        class Chain { extend() { return this; } }

        let chain = new Chain();
        for (let i = 0; i < 10; i++) {
            chain = chain.extend();
        }
        ",
        "let a = 0; export function f() { a = a + 1; }",
        "let a = 0; export function f() { a += a; }",
        "let a = 0; export function f() { a ||= 1; }",
        "let a = 0; export function f() { for (;; a += 1) { break; } }",
        "let a = 0; export function f() { return a += 1; }",
        "let a = 0; export function f() { g(a += 1); }",
        "let a = 0; export function f(c = (a += 1)) { return c; }",
        "let a = 0; export function f(c) { c && (a += 1); }",
        "let a = 0; export function f(c) { c && (0, a += 1); }",
        "let a = 0; export function f(c) { c && (0, (1, a += 1)); }",
        "let a = ''; export function f() { for (const c of (a += 'x')) g(c); }",
        "let a = 0; export const f = () => a += 1;",
        "let a = 0; export function f() { return () => a++; }",
        "let a = 0; export function f() { return () => { g(a += 1); }; }",
        "let a = 0; export function f() { return () => { return a += 1; }; }",
        "let cancel = () => {}; export function f() { return () => { cancel = cancel?.(); }; }",
        "export function f() { let a = 0; for (let i = 0; i < 10; i++) { a = a + 1; } }",
        "export function f() { let a = 0; for (let i = 0; i < 10; i++) { a += a; } }",
        "export function f() { let a = 0; for (let i = 0; i < 10; i++) { a ||= 1; } }",
        "export function f() { let a = 0; for (let i = 0; i < 10; i++) { a = a++; } }",
        "let n = 0; export async function load() { await import(`./mod.js?v=${++n}`); }",
        "let n = 0; import('./mod.js', { with: { version: `${++n}` } });",
        "const path = './mod.js'; (import(path), 0);",
    ];
    let fail = vec![
        "
        function foo() {
            return foo
        }
        ",
        "
        const foo = () => {
            return foo
        }
        ",
        "
        let cancel = () => {};
        cancel = cancel?.();
        ",
        "
        let cancel = () => {};
        { cancel = cancel?.(); }
        ",
        "
        class Chain { extend() { return this; } }

        let chain = new Chain();
        chain = chain.extend();
        ",
        "let a = 0; export function f() { a += 1; }",
        "let a = 0; export function f() { a **= 2; }",
        "let a = 0; addEventListener('x', () => { a += 1; });",
        "let a = 0; addEventListener('x', async () => { a <<= 1; });",
        "let a = 0; export function f() { (0, a += 1); }",
        "let a = 0; export class C { m() { a += 1; } }",
        // The callback that changes `a` is returned or passed, but its own body discards the result.
        "let a = 0; export function f() { return () => { a += 1; }; }",
        "let a = 0; export function f() { return () => { a++; }; }",
        "let a = 0; export function f() { return function () { a++; }; }",
        "let a = 0; export function f() { return { inc() { a += 1; } }; }",
        "let a = 0; export function f() { return class { static { a += 1; } }; }",
        "let a = 0; export function f(xs) { return xs.map((x) => { a += x; }); }",
        "let a = 0; export const f = () => g(() => { a += 1; });",
        "let a = 0; export const f = () => () => { a += 1; };",
        "let a = 0; export function F() { return <button onClick={() => { a += 1; }} />; }",
        "export function f() { let a = 0; return () => { a++; }; }",
        "export function f() { return () => { let a = 0; a = a + 1; }; }",
        "export function total(items) { let sum = 0; for (const item of items) { sum += item; } }",
        "export function count(items) { let n = 0; for (let i = 0; i < items.length; i++) { n++; } }",
        "export function whileLoop(items) { let sum = 0; while (items.length) { sum += items.pop(); } }",
        "export function doWhileLoop(cond) { let n = 0; do { n++; } while (cond); }",
        "export function forInLoop(obj) { let n = 0; for (const k in obj) { n++; void k; } }",
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-vars-self-use")
        .test_and_snapshot();
}

#[test]
fn test_vars_self_use_js() {
    let pass = vec![
        // https://github.com/oxc-project/oxc/issues/11215
        "export function promisify() { var fn; function fn() {} return fn; }",
        // https://github.com/VSC-NeuroPilot/neuropilot/blob/5fb53e68ad41fa74c0114e1639473909173279d3/src/rce.ts#L128-L202
        "const sink = {}; const promise = new Promise(resolve => { sink.callback = async () => { return promise; }; void resolve; }); console.log(sink);",
        "const value = factory(() => { return value; });",
        "const value = new Factory(() => { return value; });",
        "let value; consume(value = () => { return value; });",
        "let value; consume(value = () => { return value(); });",
    ];

    let fail = vec![
        // https://github.com/oxc-project/oxc/issues/11215
        "export function promisify() { var fn; function fn() { fn() } }",
        "const value = (() => () => { return value; })();",
        "let value; consume((value = () => value, 0));",
        "let value; consume((value = () => value(), 0));",
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .change_rule_path_extension("js")
        .intentionally_allow_no_fix_tests()
        .test();
}

#[test]
fn discarded_instance_initializers() {
    let pass = vec![
        "let f = () => 0; (class { static field = f() }, 0);",
        "let f = () => 0; (class { [f()] = 0 }, 0);",
        "let f = () => 0; (class { static accessor field = f() }, 0);",
        "let f = () => 0; (class { accessor [f()] = 0 }, 0);",
    ];
    let fail = vec![
        "let C; (C = class { field = new C() }, 0);",
        "let C; (C = class { accessor field = new C() }, 0);",
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .test();
}

#[test]
fn test_vars_discarded_reads() {
    let pass = vec![
        // https://github.com/oxc-project/oxc/pull/4445#issuecomment-2254122889
        "
        (() => {
            const t = import.meta.url,
                s = {};
            return '' !== t && (s.resourcesUrl = new URL('.', t).href), e(s);
        })();
        ",
        "var a; b !== '' && (x = a, f(c))",
        "
        class Test {
            async updateContextGroup(t, i, s = !0) {
                s ? await this.leave(i) : await this.join(t, i), false;
            }
        }

        new Test();
        ",
        "function foo(a) {
            const Bar = require('./bar');
            a instanceof Bar && (this.a = a);
        }
        foo(1)
        ",
        "function foo(a) {
            const Bar = require('./bar');
            (a instanceof Bar && (this.a = a), this.b = 1);
        }
        foo(1)
        ",
        "function foo(a) {
            const Bar = require('./bar');
            (a instanceof Bar && (this.a ||= 2), this.b = 1);
        }
        foo(1)
        ",
        "function foo(a) {
            const bar = require('./bar');
            (a in bar && (this.a = a), this.b = 1);
        }
        foo(1)
        ",
        // https://github.com/oxc-project/oxc/issues/10806
        "export function f1(fn: () => Promise<void>) {
            return async () => (await fn(), 1)
        }",
        "export function f2(fn: () => Promise<void>) {
            return function* () {
                return (yield fn(), 1);
            }
        }",
        // https://github.com/oxc-project/oxc/issues/12592
        "export const Foo = ({ onDismiss }) => {
            const { remove } = useToaster();
            return (
                <button onClick={() => (onDismiss?.(), remove())}>x</button>
            );
        };",
        "let a = (v) => v; module.exports = (x, y) => (x ? a(y) : 0, y);",
        "let a = (v) => v; module.exports = (x, y) => (x ? 0 : a(y), y);",
        "let a = (v) => v; module.exports = (x, y) => (x && a(y), y);",
        "let a = (v) => v; module.exports = (x, y) => (x || a(y), y);",
        "let a = (v) => v; module.exports = (x, y) => (x ?? a(y), y);",
        "module.exports = (x, y, a) => (x ? a(y) : 0, y);",
        "module.exports = (x, y, a) => (x && a(y), y);",
        "module.exports = (x, y, a) => (x ? new a(y) : 0, y);",
        "module.exports = (x, y, a) => (x ? a?.(y) : 0, y);",
        "module.exports = (x, y, a) => (x ? (0, a)(y) : 0, y);",
        "module.exports = (x, y, a) => (x ? a((y, 0)) : 0, y);",
        "module.exports = (x, y, a) => (x ? (a(y), 0) : 0, y);",
    ];

    let fail = vec![
        "
        function foo(a) { return (a, 0); }
        foo(1);
        ",
        "
        const I = (e) => (l) => {
            e.push(l), n || false;
        };
        ",
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-vars-discarded-read")
        .test_and_snapshot();
}

#[test]
fn test_vars_reassignment() {
    let pass = vec![
        "let i = 0; someFunction(i++);",
        "
        const thunk = () => 3;
        let result = undefined;
        result &&= thunk();
        console.log(result);
        ",
        r"
        const thunk = () => 3;
        {
            let a = thunk();
            console.log(a);
        }
        ",
        "let a = 0; let b = a++; f(b);",
        // implicit returns
        "
		let i = 0;
        const func = () => 'value: ' + i++;
        func();
        ",
        // parenthesis are transparent
        "let a = 0; let b = ((a++)); f(b);",
        // type casting is transparent
        "let a = 0; let b = a as any; f(b);",
        "let a = 0; let b = a as unknown as string as unknown as number; f(b);",
        "let a = 0; let b = a++ as string | number; f(b);",
        // pathological sequence assignments
        "let a = 0; let b = (0, a++); f(b);",
        "let a = 0; let b = (0, (a++)); f(b);",
        "let a = 0; let b = (0, (a++) as string | number); f(b);",
        "let a = 0; let b = (0, (0, a++)); f(b);",
        "let a = 0; let b = (0, (((0, a++)))); f(b);",
        "let a = 0; let b = (0, a) + 1; f(b);",
        // reassignment in conditions
        "
        function foo() {
            if (i++ === 0) {
                return 'zero';
            } else {
                return 'not zero';
            }
            var i = 0;
        }
        foo();
        ",
        "
        let i = 10;
        while (i-- > 0) {
            console.log('countdown');
        };
        ",
        "
        let i = 10;
        do {
            console.log('countdown');
        } while(i-- > 0);
        ",
        "let i = 0; i > 0 ? 'positive' : 'negative';",
        "let i = 0; i > 0 && console.log('positive');",
    ];

    let fail = vec![
        "let a = 1; a ||= 2;",
        "let a = 0; a = a + 1;",
        // type casting is transparent
        "let a = 0; a = a++ as any;",
        "let a = 0; a = a as unknown as string as unknown as number;",
        // pathological sequence assignments
        "let a = 0; a = ++a;",
        "let a = 0; a = (0, ++a);",
        "let a = 0; a = (a++, 0);",
        "let a = 0; let b = (a++, 0); f(b);",
        "let a = 0; let b = (0, (a++, 0)); f(b);",
        "let a = 0; let b = ((0, a++), 0); f(b);",
        "let a = 0; let b = (a, 0) + 1; f(b);",
        "let a = 0, b = 1; let c = b = a = 1; f(c+b);",
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-vars-reassignment")
        .test_and_snapshot();
}

#[test]
fn test_vars_destructure() {
    let pass = vec![
        (
            "const { a, ...rest } = obj; console.log(rest)",
            Some(json![[{ "ignoreRestSiblings": true }]]),
        ),
        (
            "const { a, ...rest } = obj; console.log(rest)",
            Some(json!( [{ "ignoreRestSiblings": true, "vars": "all" }] )),
        ),
        (
            "const { a, ...rest } = obj; console.log(rest)",
            Some(json!( [{ "ignoreRestSiblings": true, "vars": "local" }] )),
        ),
        (
            "const {a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r: [x, ,_y], ...rest} = obj; use(x, rest)",
            Some(json!([{ "ignoreRestSiblings": true, "destructuredArrayIgnorePattern": "^_" }])),
        ),
        (
            "const [,,,,,,,,,,,,,,,,,_x,{y, ...tail}] = xs; use(tail)",
            Some(json!([{ "ignoreRestSiblings": true, "destructuredArrayIgnorePattern": "^_" }])),
        ),
        // https://github.com/oxc-project/oxc/issues/4888
        (
            "const { text, ...dbEntry } = entry; return doSomething({ ...dbEntry, someOtherProp });",
            Some(json!([{
                "args": "none",
                "caughtErrors": "none",
                "ignoreRestSiblings": true,
                "vars": "all"
            }])),
        ),
    ];
    let fail = vec![
        ("const { a, ...rest } = obj", Some(json!( [{ "ignoreRestSiblings": true }] ))),
        ("const [a, ...rest] = arr", Some(json!( [{ "ignoreRestSiblings": true }] ))),
        (
            "const { a: { b }, ...rest } = obj; console.log(a)",
            Some(json!( [{ "ignoreRestSiblings": true }] )),
        ),
        (
            "const { a: { b }, ...rest } = obj; console.log(rest)",
            Some(json!( [{ "ignoreRestSiblings": true }] )),
        ),
        // https://github.com/oxc-project/oxc/issues/4839
        (r#"const l="",{e}=r"#, None),
    ];

    let fix = vec![
        // single destructure
        ("const { a } = obj;", "", None, FixKind::DangerousSuggestion),
        ("const [a] = arr;", "", None, FixKind::DangerousSuggestion),
        // multi destructure
        (
            "const { a, b } = obj; f(b)",
            "const { b } = obj; f(b)",
            None,
            FixKind::DangerousSuggestion,
        ),
        ("const [a, b] = arr; f(b)", "const [,b] = arr; f(b)", None, FixKind::DangerousSuggestion),
        ("const [a, b] = arr; f(a)", "const [a] = arr; f(a)", None, FixKind::DangerousSuggestion),
        (
            "const [a, b, c] = arr; f(a, c)",
            "const [a, ,c] = arr; f(a, c)",
            None,
            FixKind::DangerousSuggestion,
        ),
        ("let [f,\u{a0}a]=p", "let [,a]=p", None, FixKind::DangerousSuggestion),
        (
            "const { a\u{feff}, b } = obj; f(b)",
            "const { b } = obj; f(b)",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const [a,\u{feff}b] = arr; f(a)",
            "const [a] = arr; f(a)",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const [a, b, c, d, e] = arr; f(a, e)",
            "const [a, ,c, ,e] = arr; f(a, e)",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const [a, b, c, d, e, f] = arr; fn(a, e)",
            "const [a, ,c, ,e] = arr; fn(a, e)",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const { foo: fooBar, baz } = obj; f(baz);",
            "const { baz } = obj; f(baz);",
            None,
            FixKind::DangerousSuggestion,
        ),
        // multi destructure with rename
        (
            "const { a: foo, b: bar } = obj; f(bar)",
            "const { b: bar } = obj; f(bar)",
            None,
            FixKind::DangerousSuggestion,
        ),
        // deleting a property would add it to a referenced rest element
        (
            "const { a, ...rest } = obj; f(rest)",
            "const { a, ...rest } = obj; f(rest)",
            None,
            FixKind::All,
        ),
        (
            "const { a, b, ...rest } = obj; f(a, rest)",
            "const { a, b, ...rest } = obj; f(a, rest)",
            None,
            FixKind::All,
        ),
        (
            "const { a = 1, ...rest } = obj; f(rest)",
            "const { a = 1, ...rest } = obj; f(rest)",
            None,
            FixKind::All,
        ),
        (
            "const { a: foo, ...rest } = obj; f(rest)",
            "const { a: foo, ...rest } = obj; f(rest)",
            None,
            FixKind::All,
        ),
        (
            "const { [key]: a, ...rest } = obj; f(rest)",
            "const { [key]: a, ...rest } = obj; f(rest)",
            None,
            FixKind::All,
        ),
        (
            "const { a, ...rest } = obj, b = 1; f(rest, b)",
            "const { a, ...rest } = obj, b = 1; f(rest, b)",
            None,
            FixKind::All,
        ),
        // unchanged: an unused rest element, its siblings, and array elements
        (
            "const { a, ...rest } = obj; f(a)",
            "const { a, } = obj; f(a)",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const { a, b, ...rest } = obj; f(a)",
            "const { a, ...rest } = obj; f(a)",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const [a, ...rest] = arr; f(rest)",
            "const [,...rest] = arr; f(rest)",
            None,
            FixKind::DangerousSuggestion,
        ),
        // TODO: destructures in VariableDeclarations with more than one declarator
        (r#"const l="",{e}=r"#, r"const {e}=r", None, FixKind::All),
        // renames keep the key of a shorthand property
        (
            "let { x, ...rest } = obj; x = 2; f(rest);",
            "let { x: _x, ...rest } = obj; _x = 2; f(rest);",
            None,
            FixKind::DangerousFix,
        ),
        (
            "let { x = 1, ...rest } = obj; x = 2; f(rest);",
            "let { x: _x = 1, ...rest } = obj; _x = 2; f(rest);",
            None,
            FixKind::DangerousFix,
        ),
        (
            "let { a: { x } } = obj; x = 2;",
            "let { a: { x: _x } } = obj; _x = 2;",
            None,
            FixKind::DangerousFix,
        ),
        (
            "let [{ x } = {}] = arr; x = 2;",
            "let [{ x: _x } = {}] = arr; _x = 2;",
            None,
            FixKind::DangerousFix,
        ),
        (
            "let { x }: { x: number } = obj; x = 2;",
            "let { x: _x }: { x: number } = obj; _x = 2;",
            None,
            FixKind::DangerousFix,
        ),
        (
            "for (const { x, ...rest } of arr) f(rest);",
            "for (const { x: _x, ...rest } of arr) f(rest);",
            None,
            FixKind::DangerousFix,
        ),
        (
            "let x, rest; ({ x, ...rest } = obj); f(rest);",
            "let _x, rest; ({ x: _x, ...rest } = obj); f(rest);",
            None,
            FixKind::DangerousFix,
        ),
        (
            "let x, rest; ({ x = 1, ...rest } = obj); f(rest);",
            "let _x, rest; ({ x: _x = 1, ...rest } = obj); f(rest);",
            None,
            FixKind::DangerousFix,
        ),
        (
            "let a: number | { a: number } = 0; a = { a };",
            "let _a: number | { a: number } = 0; _a = { a: _a };",
            None,
            FixKind::DangerousFix,
        ),
        // renames of other destructured bindings are unchanged
        (
            "let x, y; x = ({ y = x } = obj); f(y);",
            "let _x, y; _x = ({ y = _x } = obj); f(y);",
            None,
            FixKind::DangerousFix,
        ),
        (
            "let [x, ...rest] = arr; x = 2; f(rest);",
            "let [_x, ...rest] = arr; _x = 2; f(rest);",
            None,
            FixKind::DangerousFix,
        ),
        (
            "let { x: y, ...rest } = obj; y = 2; f(rest);",
            "let { x: _y, ...rest } = obj; _y = 2; f(rest);",
            None,
            FixKind::DangerousFix,
        ),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .expect_fix(fix)
        .with_snapshot_suffix("oxc-vars-destructure")
        .test_and_snapshot();
}

#[test]
fn test_vars_catch() {
    let pass = vec![
        ("try {} catch (e) { throw e }", None),
        ("try {} catch (e) { }", Some(json!([{ "caughtErrors": "none" }]))),
        (
            "try {} catch (err) { console.error(err) }",
            Some(json!([{ "caughtErrors": "none", "reportUsedIgnorePattern": true }])),
        ),
        ("try {} catch { }", None),
        ("try {} catch(_) { }", Some(json!([{ "caughtErrorsIgnorePattern": "^_" }]))),
        (
            "try {} catch(_) { }",
            Some(json!([{ "caughtErrors": "all", "caughtErrorsIgnorePattern": "^_" }])),
        ),
        (
            "try {} catch(_e) { }",
            Some(json!([{ "caughtErrors": "all", "caughtErrorsIgnorePattern": "^_" }])),
        ),
        // a defaulted element is not a direct array destructure
        (
            "try { throw [1] } catch ([error = 0]) { console.log(error) }",
            Some(
                json!([{ "caughtErrors": "none", "destructuredArrayIgnorePattern": "^error$", "reportUsedIgnorePattern": true }]),
            ),
        ),
    ];

    let fail = vec![
        ("try {} catch (e) { }", Some(json!([{ "caughtErrors": "all" }]))),
        ("try {} catch(_) { }", None),
        (
            "try {} catch(_) { }",
            Some(json!([{ "caughtErrors": "all", "varsIgnorePattern": "^_" }])),
        ),
        (
            "try {} catch(foo) { }",
            Some(json!([{ "caughtErrors": "all", "caughtErrorsIgnorePattern": "^ignored" }])),
        ),
        (
            "try {} catch(_err) { console.error(_err) }",
            Some(
                json!([{ "caughtErrors": "all", "caughtErrorsIgnorePattern": "^_", "reportUsedIgnorePattern": true }]),
            ),
        ),
        // The `var` is unused, but its initializer writes the catch parameter.
        ("function f() { try { throw 0 } catch (e) { var e = 1; console.log(e) } } f();", None),
        // The catch parameter is unused, but the `var` initializer writes it.
        ("function f() { try { throw 0 } catch (e) { var e = 1 } return e } f();", None),
        ("try { throw { keep: 1 } } catch ({ unused, keep }) { console.log(keep) }", None),
    ];

    // these suggestion fixes are safe
    let fix = vec![
        ("try {} catch (error) { }", "try {} catch  { }", None, FixKind::Suggestion),
        (
            "try { const x = (1 + 1); } catch (error) { }",
            "try { const x = (1 + 1); } catch  { }",
            None,
            FixKind::Suggestion,
        ),
        // destructuring patterns are kept, since they bind other names and can throw
        ("try {} catch ({ msg }) { }", "try {} catch ({ msg }) { }", None, FixKind::Suggestion),
        (
            "try { throw { keep: 1 } } catch ({ unused, keep }) { console.log(keep) }",
            "try { throw { keep: 1 } } catch ({ unused, keep }) { console.log(keep) }",
            None,
            FixKind::Suggestion,
        ),
        // spacing
        ("try {} catch (e) { }", "try {} catch  { }", None, FixKind::Suggestion),
        ("try {} catch(e){ }", "try {} catch{ }", None, FixKind::Suggestion),
        ("try {} catch (      e) { }", "try {} catch  { }", None, FixKind::Suggestion),
        ("try {} catch (      e \t\n ) { }", "try {} catch  { }", None, FixKind::Suggestion),
        // comments
        ("try {} catch (/* comment() */ e) { }", "try {} catch  { }", None, FixKind::Suggestion),
        ("try {} catch (e /* comment() */) { }", "try {} catch  { }", None, FixKind::Suggestion),
        (
            "try {} catch /* comment */ (e) { }",
            "try {} catch /* comment */  { }",
            None,
            FixKind::Suggestion,
        ),
        (
            r"try {} catch (
            // comment
            // ()
            e) { }",
            "try {} catch  { }",
            None,
            FixKind::Suggestion,
        ),
        // typescript
        ("try {} catch (error: Error) { }", "try {} catch  { }", None, FixKind::Suggestion),
        (
            "try {} catch (error: (typeof thing)[number]) { }",
            "try {} catch  { }",
            None,
            FixKind::Suggestion,
        ),
        // Removing the parameter would redirect these references to an outer binding or a global.
        ("try {} catch (e) { e += 1 }", "try {} catch (e) { e += 1 }", None, FixKind::All),
        ("try {} catch (e) { (e, 0) }", "try {} catch (e) { (e, 0) }", None, FixKind::All),
        (
            "try {} catch (e) { const x: typeof e = 0; f(x) }",
            "try {} catch (e) { const x: typeof e = 0; f(x) }",
            Some(json!([{ "reportVarsOnlyUsedAsTypes": true }])),
            FixKind::All,
        ),
        ("try {} catch (e) { e = 1 }", "try {} catch (e) { e = 1 }", None, FixKind::All),
        ("try {} catch (e) { e++ }", "try {} catch (e) { e++ }", None, FixKind::All),
        ("try {} catch (e) { [e] = [1] }", "try {} catch (e) { [e] = [1] }", None, FixKind::All),
        (
            "try {} catch (e) { for (e of [1]) {} }",
            "try {} catch (e) { for (e of [1]) {} }",
            None,
            FixKind::All,
        ),
        (
            "let f; try {} catch (e) { f = () => { e += 1 } } f();",
            "let f; try {} catch (e) { f = () => { e += 1 } } f();",
            None,
            FixKind::All,
        ),
        (
            "let e = 0; try {} catch (e) { e = 1 } console.log(e);",
            "let e = 0; try {} catch (e) { e = 1 } console.log(e);",
            None,
            FixKind::All,
        ),
        // Removing either declaration would retarget the `var` initializer, so no fix applies.
        (
            "function f() { try { throw 0 } catch (e) { var e = 1; console.log(e) } } f();",
            "function f() { try { throw 0 } catch (e) { var e = 1; console.log(e) } } f();",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "function f() { try { throw 0 } catch (e) { var e = 1 } return e } f();",
            "function f() { try { throw 0 } catch (e) { var e = 1 } return e } f();",
            None,
            FixKind::DangerousSuggestion,
        ),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .expect_fix(fix)
        .with_snapshot_suffix("oxc-vars-catch")
        .test_and_snapshot();
}

#[test]
fn test_vars_using() {
    let pass = vec![
        ("using a = 1; console.log(a)", None),
        ("using a = 1;", Some(serde_json::json!([{ "ignoreUsingDeclarations": true }]))),
        ("await using a = 1;", Some(serde_json::json!([{ "ignoreUsingDeclarations": true }]))),
    ];

    let fail = vec![("using a = 1;", None), ("await using a = 1;", None)];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-vars-using")
        .test_and_snapshot();
}

#[test]
fn test_functions() {
    let pass = vec![
        "function foo() {}\nfoo()",
        "const a = () => {}; a();",
        "var foo = function foo() {}\n foo();",
        "var foo = function bar() {}\n foo();",
        "var foo; foo = function bar() {}; foo();",
        "
        const obj = {
            foo: function foo () {}
        }
        f(obj)
        ",
        "
        function foo() {}
        function bar() { foo() }
        bar()
        ",
        "
        function foo() {}
        if (true) {
            foo()
        }
        ",
        "
        function main() {
            function foo() {}
            if (true) { foo() }
        }
        main()
        ",
        "
        function foo() {
        return function bar() {}
        }
        foo()()
        ",
        "
        import debounce from 'debounce';

        const debouncedFoo = debounce(function foo() {
            console.log('do a thing');
        }, 100);

        debouncedFoo();
        ",
        // FIXME
        "
            const createIdFactory = ((): (() => string) => {
                let count = 0;
                return () => `${count++}`
        })();

        const getId = createIdFactory();
        console.log(getId());
            ",
        // calls on optional chains should be valid
        "
        let foo = () => {};
        foo?.();
        ",
        "
        function foo(a: number): number;
        function foo(a: number | string): number {
            return Number(a)
        }
        foo();
        ",
        "export const Component = () => <button onClick={function onClick(e) { console.log(e) }} />",
        // https://github.com/oxc-project/oxc/pull/4445#issuecomment-2254122889
        "
        Promise.withResolvers ||
            (Promise.withResolvers = function withResolvers<T>() {
                let resolve!: (value: T | PromiseLike<T>) => void;
                let reject!: (reason: unknown) => void;

                const promise = new this<T>((promiseResolve, promiseReject) => {
                    resolve = promiseResolve;
                    reject = promiseReject;
                });

                return {
                    resolve,
                    reject,
                    promise,
                };
            });
        ",
        "const foo = () => function bar() { }\nfoo()",
        "module.exports.foo = () => function bar() { }",
        // https://github.com/oxc-project/oxc/issues/5406
        "
        export function log(message: string, ...interpolations: unknown[]): void;
        export function log(message: string, ...interpolations: unknown[]): void {
            console.log(message, interpolations);
        }
        ",
        "declare function func(strings: any, ...values: any[]): object",
    ];

    let fail = vec![
        "function foo() {}",
        "function foo() { foo() }",
        "const foo = () => { function bar() { } }\nfoo()",
        "
        export function log(message: string, ...interpolations: unknown[]): void;
        export function log(message: string, ...interpolations: unknown[]): void {
            console.log(message);
        }
        ",
        "
        export function log(...messages: unknown[]): void {
            return;
        }
        ",
    ];

    let fix = vec![
        // function declarations are never removed
        ("function foo() {}", "function foo() {}", None, FixKind::DangerousSuggestion),
        (
            "function foo() { function bar() {} }",
            "function foo() { function bar() {} }",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "function foo() { function bar() {} }\nfoo()",
            "function foo() { function bar() {} }\nfoo()",
            None,
            FixKind::DangerousSuggestion,
        ),
        // function expressions + arrow functions are not removed if declared in
        // the root scope
        (
            "const foo = function foo() {}",
            "const foo = function foo() {}",
            None,
            FixKind::DangerousSuggestion,
        ),
        (r"const foo = () => {}", r"const foo = () => {}", None, FixKind::DangerousSuggestion),
        // function expressions + arrow functions are removed if not declared in
        // root scope
        (
            "
                function foo() { const bar = function bar() {} }
                foo();
            ",
            "
                function foo() {  }
                foo();
            ",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "
                function foo() { const bar = x => x }
                foo();
            ",
            "
                function foo() {  }
                foo();
            ",
            None,
            FixKind::DangerousSuggestion,
        ),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .with_snapshot_suffix("oxc-functions")
        .expect_fix(fix)
        .test_and_snapshot();
}

#[test]
fn test_self_call() {
    let pass = vec![
        "const _thunk = (function createThunk(count) {
            if (count === 0) return () => count
            return () => createThunk(count - 1)()
        })()",
        "const f = () => f(); f();",
        "export function run(cb) { cb = () => cb(); return cb(); }",
        "export function outer(value) { return () => value; }",
    ];

    let fail = vec![
        // Functions that call themselves are considered unused, even if that
        // call happens within an inner function.
        "function foo() { return function bar() { return foo() } }",
        // Classes that construct themselves are considered unused
        "class Foo {
            static createFoo() {
                return new Foo();
            }
        }",
        "class Foo {
            static createFoo(): Foo {
                return new Foo();
            }
        }",
        "class Point {
            public x: number;
            public y: number;
            public add(other): Point {
                const p = new Point();
                p.x = this.x + (other as Point).x;
                p.y = this.y + (other as Point).y;
                return p;
            }
        }
        ",
        // FIXME
        // "class Foo {
        //     inner: any
        //     public foo(): Foo {
        //         if(this.inner?.constructor.name === Foo.name) {
        //             return this.inner;
        //         } else {
        //             return new Foo();
        //         }
        //     }
        // }",
        "let f; f = () => f();",
        "var f; var f = () => f();",
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-self-call")
        .test_and_snapshot();
}

#[test]
fn test_imports() {
    let pass = vec![
        ("import { a } from 'b'; console.log(a)", None),
        ("import * as a from 'a'; console.log(a)", None),
        ("import a from 'a'; console.log(a)", None),
        ("import { default as a } from 'a'; console.log(a)", None),
        (
            "import { createElement } from 'preact/compat';",
            Some(json!([{ "varsIgnorePattern": "^(h|React|createElement)$" }])),
        ),
        (
            "import { createElement } from 'preact/compat';",
            Some(json!([{ "args": "none", "varsIgnorePattern": "^(h|React|createElement)$" }])),
        ),
    ];
    let fail = vec![
        ("import { a } from 'a'", None),
        ("import * as a from 'a'", None),
        ("import { a as b } from 'a'; console.log(a)", None),
    ];

    let fix = vec![
        // None used
        ("import foo from './foo';", "", None, FixKind::DangerousSuggestion),
        ("import * as foo from './foo';", "", None, FixKind::DangerousSuggestion),
        ("import { Foo } from './foo';", "", None, FixKind::DangerousSuggestion),
        ("import { Foo as Bar } from './foo';", "", None, FixKind::DangerousSuggestion),
        // The line break after the import is removed with it
        (
            "import foo from './foo';\nexport {};\n",
            "export {};\n",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "import foo from './foo';\r\nexport {};\r\n",
            "export {};\r\n",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "import foo from './foo';\rexport {};\r",
            "export {};\r",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "import foo from './foo';\n\r\nexport {};\n",
            "\r\nexport {};\n",
            None,
            FixKind::DangerousSuggestion,
        ),
        // Some used
        (
            "import foo, { bar } from './foo'; bar();",
            "import { bar } from './foo'; bar();",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "import foo, { bar } from './foo'; foo();",
            "import foo from './foo'; foo();",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "import { foo, bar, baz } from './foo'; foo(bar);",
            "import { foo, bar } from './foo'; foo(bar);",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "import { foo, bar, baz } from './foo'; foo(baz);",
            "import { foo, baz } from './foo'; foo(baz);",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "import { foo, bar, baz } from './foo'; bar(baz);",
            "import { bar, baz } from './foo'; bar(baz);",
            None,
            FixKind::DangerousSuggestion,
        ),
        // type imports
        (
            "import { type foo, bar } from './foo'; bar();",
            "import { bar } from './foo'; bar();",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "import { foo, type bar, baz } from './foo'; foo(baz);",
            "import { foo, baz } from './foo'; foo(baz);",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "import foo, { type bar } from './foo'; foo();",
            "import foo from './foo'; foo();",
            None,
            FixKind::DangerousSuggestion,
        ),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .expect_fix(fix)
        .with_snapshot_suffix("oxc-imports")
        .test_and_snapshot();
}

#[test]
fn test_fix_options() {
    let pass = vec![];
    let fail = vec![
        ("import foo from './foo';", Some(json!([{ "fix": { "imports": "off" } }]))),
        ("let a = 1;", Some(json!([{ "fix": { "variables": "off" } }]))),
    ];

    let fix = vec![
        (
            "let a = 1;",
            "",
            Some(json!([{ "fix": { "imports": "off" } }])),
            FixKind::DangerousSuggestion,
        ),
        (
            "import foo from './foo';",
            "",
            Some(json!([{ "fix": { "variables": "off" } }])),
            FixKind::DangerousSuggestion,
        ),
        ("import foo from './foo';", "", None, FixKind::DangerousSuggestion),
        (
            "import foo from './foo';",
            "",
            Some(json!([{ "fix": { "imports": "fix" } }])),
            FixKind::DangerousFix,
        ),
        ("let a = 1;", "", Some(json!([{ "fix": { "variables": "fix" } }])), FixKind::DangerousFix),
        (
            "import foo from './foo';",
            "",
            Some(json!([{ "fix": { "imports": "safe-fix" } }])),
            FixKind::SafeFix,
        ),
        (
            "let a = 1;",
            "",
            Some(json!([{ "fix": { "variables": "safe-fix" } }])),
            FixKind::DangerousFix, // safe-fix is not applicable to variables
        ),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail).expect_fix(fix).test();
}

#[test]
fn test_used_declarations() {
    let pass = vec![
        // function declarations passed as arguments, used in assignments, etc. are used, even if they are
        // first put into an intermediate (e.g. an object or array)
        "arr.reduce(function reducer (acc, el) { return acc + el }, 0)",
        "console.log({ foo: function foo() {} })",
        "console.log({ foo: function foo() {} as unknown as Function })",
        "test.each([ function foo() {} ])('test some function', (fn) => { expect(fn(1)).toBe(1) })",
        "export default { foo() {}  }",
        "const arr = [function foo() {}, function bar() {}]; console.log(arr[0]())",
        "const foo = function foo() {}; console.log(foo())",
        "const foo = function bar() {}; console.log(foo())",
        // Class expressions behave similarly
        "console.log([class Foo {}])",
        "export default { foo: class Foo {} }",
        "export const Foo = class Foo {}",
        "export const Foo = class Bar {}",
        "export const Foo = @SomeDecorator() class Foo {}",
    ];
    let fail = vec![];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-used-declarations")
        .test_and_snapshot();
}

#[test]
fn test_exports() {
    let pass = vec![
        "export const a = 1; console.log(a)",
        "export function foo() {}",
        "export default function foo() {}",
        "export class A {}",
        "export interface A {}",
        "export type A = string",
        "export enum E { }",
        // default exports
        "export default class Foo {}",
        "export default [ class Foo {} ];",
        "export default { foo() {} };",
        "export default { foo: function foo() {} };",
        "export default { get foo() {} };",
        "export default [ function foo() {} ];",
        "export default (function foo() { return 1 })();",
        // "export enum E { A, B }",
        "const a = 1; export { a }",
        "const a = 1; export default a",
        // re-exports
        "import { a } from 'a'; export { a }",
        "import { a as b } from 'a'; export { b }",
        "export * as a from 'a'",
        "export { a, b } from 'a'",
    ];
    let fail = vec![
        "import { a as b } from 'a'; export { a }",
        r#"import { resolve } from "path";
export { resolve } from "path";"#,
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-exports")
        .test_and_snapshot();
}

#[test]
fn test_react() {
    let pass = vec![
        "
        import React from 'react';

        export const Foo = () => <div />;
        ",
        "
        // React 17 API
        import React from 'react';
        import ReactDOM from 'react-dom';

        interface Props {}
        const Component = React.forwardRef<HTMLElement, Props>(
            function Component(props, ref) {
                return <div ref={ref} {...props} />
            }
        );

        ReactDOM.render(<Component />, document.getElementById('root'));
        ",
        "
        import React from 'react';
        export class Foo extends React.Component<{}, { i: number }> {
            constructor(props) {
                super(props);
            }

            getId = () => {
            }
        }
        ",
    ];

    let fail = vec![
        "
        const React = {};

        export const Foo = () => <div />
        ",
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .test();
}

#[test]
fn test_arguments() {
    let pass = vec![
        ("function f(a, b, c, d) { return () => d } f()", None),
        ("function f(a, b, c, ...[d]) { return () => d } f()", None),
        ("function f(a, b, c = (x, y) => y, d = c) { return d } f()", None),
        ("function foo(a) { return a } foo()", None),
        ("function foo(a, b) { return b } foo()", Some(json!([{ "args": "after-used" }]))),
        ("function foo(_) {} foo()", Some(json!([{ "argsIgnorePattern": "^_" }]))),
        ("let a; a = function(a = a) {}; a();", None),
        ("let ids = arr.map(el => el.id); f(ids)", None),
        (
            "let targetId = '1234'; let user = users.find(user => user.id === targetId); f(user)",
            None,
        ),
        (
            "
        const unboxed = arr.map(el => {
            if (typeof el === 'object') return el['value']
            else return el
        })
        f(unboxed)
        ",
            None,
        ),
        // https://github.com/oxc-project/oxc/issues/15174
        // Sequence expressions with member expressions in operations with side effects

        // UpdateExpression cases
        (
            "let count = 0; export function a(c = count++) { console.log(c) } export function b(c = ++count) { console.log(c) } export function c(d = count--) { console.log(d) } export function d(c = --count) { console.log(c) }",
            None,
        ),
        ("items.reduce((acc, item) => (acc[item.action]++, acc), {})", None),
        ("items.reduce((acc, item) => (acc[item.action]--, acc), {})", None),
        ("items.reduce((acc, item) => (++acc[item.action], acc), {})", None),
        ("items.reduce((acc, item) => (--acc[item.action], acc), {})", None),
        (
            "export function fn(array: number[], index: number) { const array2 = array.slice(); array2[index]!++; return array2; }",
            None,
        ),
        (
            "export function fn(array: number[], index: number) { const array2 = array.slice(); ++array2[index]!; return array2; }",
            None,
        ),
        (
            "export function fn(array: number[], index: number) { const array2 = array.slice(); (array2[index]!)++; return array2; }",
            None,
        ),
        (
            "export function fn(array: number[], index: number) { const array2 = array.slice(); (array2[index] as number)++; return array2; }",
            None,
        ),
        // AssignmentExpression cases
        ("items.reduce((acc, item) => (acc[item.action] = 1, acc), {})", None),
        ("items.reduce((acc, item) => (acc.x[item.action] = 1, acc), {})", None),
        ("items.reduce((acc, item) => (acc[item.action] += 1, acc), {})", None),
        ("items.reduce((acc, item) => (acc[item.action] ||= 1, acc), {})", None),
        // Nested member expressions
        ("foo.bar((a, b, c) => (a[b.x][c.y]++, a))", None),
        ("foo.bar((a, b) => (a.foo[b.bar].baz++, a))", None),
        // Multiple parameters used in sequence
        ("foo.bar((a, b, c) => (b[c.x]++, a[b.y]++, a))", None),
        ("function foo(...args) { return 1 } foo()", Some(json!([{ "args": "none" }]))),
        ("function foo(...args: unknown[]) { return 1 } foo()", Some(json!([{ "args": "none" }]))),
        (
            "function foo(a, ...args: unknown[]) { return a } foo()",
            Some(json!([{ "args": "none" }])),
        ),
        // https://github.com/oxc-project/oxc/issues/26562
        // `after-used`: params before a used rest parameter are allowed
        (
            "function foo(unusedBeforeRest: string, ...usedRest: string[]) { console.log(usedRest); } foo('x', 'y');",
            Some(json!([{ "args": "after-used" }])),
        ),
        (
            "function foo(a, ...[_used]) { return _used } foo()",
            Some(json!([{ "args": "after-used", "destructuredArrayIgnorePattern": "^_" }])),
        ),
        (
            "function foo(a, ...{b, ..._ignored}) { return b } foo()",
            Some(
                json!([{ "args": "after-used", "ignoreRestSiblings": true, "argsIgnorePattern": "^_" }]),
            ),
        ),
    ];
    let fail = vec![
        ("function foo(a) {} foo()", None),
        ("window.addEventListener('logModel', function (_) { doSomething() })", None),
        ("function foo(a: number) {} foo()", None),
        ("function foo({ a }, b) { return b } foo()", Some(json!([{ "args": "after-used" }]))),
        ("function foo(...args: typeof args) {} foo()", None),
        ("function foo(...args: unknown[]): args is string[] { return true } foo()", None),
        ("function foo(...unused) {} foo()", Some(json!([{ "argsIgnorePattern": "^ignored" }]))),
        ("function foo(...args) { return 1 } foo()", Some(json!([{ "args": "after-used" }]))),
        ("function foo(...args: unknown[]) { return 1 } foo()", Some(json!([{ "args": "all" }]))),
        ("let count = 0; function foo(c = (count++, 0)) { console.log(c) } foo()", None),
        (
            "function foo(a, ...[_ignored]) {} foo()",
            Some(json!([{ "args": "after-used", "destructuredArrayIgnorePattern": "^_" }])),
        ),
        (
            "function foo(a, ...{b, ..._ignored}) {} foo()",
            Some(
                json!([{ "args": "after-used", "ignoreRestSiblings": true, "argsIgnorePattern": "^_" }]),
            ),
        ),
        // ignored bindings in later parameters do not make earlier parameters used
        (
            "export function f(unused, [_ignored]) {}",
            Some(json!([{ "args": "after-used", "destructuredArrayIgnorePattern": "^_" }])),
        ),
        (
            "export function f(unused, { a, ...rest }) {}",
            Some(json!([{ "args": "after-used", "ignoreRestSiblings": true }])),
        ),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-arguments")
        .test_and_snapshot();
}

#[test]
fn test_argument_parameter_rename_fix() {
    let pass: Vec<(&str, Option<serde_json::Value>)> = vec![];
    let fail: Vec<(&str, Option<serde_json::Value>)> = vec![];
    let fix = vec![
        (
            "function foo(unused = 1) {} foo()",
            "function foo(_unused = 1) {} foo()",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "function foo(unused) {} foo()",
            "function foo(_unused) {} foo()",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const foo = function(unused) {}; foo()",
            "const foo = function(_unused) {}; foo()",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const foo = (unused) => {}; foo()",
            "const foo = (_unused) => {}; foo()",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const obj = { method(unused) {} }; obj.method()",
            "const obj = { method(_unused) {} }; obj.method()",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "function foo(unused, _unused) { console.log(_unused) } foo()",
            "function foo(_unused0, _unused) { console.log(_unused) } foo()",
            Some(json!([{ "args": "all", "argsIgnorePattern": "^_" }])),
            FixKind::DangerousSuggestion,
        ),
        (
            "class Foo { method(@dec unused: string) {} } new Foo().method('x')",
            "class Foo { method(@dec _unused: string) {} } new Foo().method('x')",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const marker = 1; class Foo { method(@dec(marker) unused: string) {} } new Foo().method('x')",
            "const marker = 1; class Foo { method(@dec(marker) _unused: string) {} } new Foo().method('x')",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const _unused = 1; function foo(unused) { return _unused } foo()",
            "const _unused = 1; function foo(_unused0) { return _unused } foo()",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const _unused = 1; function foo(unused) { return function() { return _unused } } foo()",
            "const _unused = 1; function foo(_unused0) { return function() { return _unused } } foo()",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "function foo(unused) { return _unused } foo()",
            "function foo(_unused0) { return _unused } foo()",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "function foo(unused) { { let _unused = 1; console.log(_unused); } } foo()",
            "function foo(_unused) { { let _unused = 1; console.log(_unused); } } foo()",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "type _unused = number; function foo(unused: _unused) {} foo(1 as _unused)",
            "type _unused = number; function foo(_unused: _unused) {} foo(1 as _unused)",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "function foo(unused: _unused) {} foo(1 as _unused)",
            "function foo(_unused: _unused) {} foo(1 as _unused)",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const _unused = 1; function foo(unused: typeof _unused) {} foo(1)",
            "const _unused = 1; function foo(_unused0: typeof _unused) {} foo(1)",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "const _unused = 1; class Foo { method(@dec unused: string) { return _unused } } new Foo().method('x')",
            "const _unused = 1; class Foo { method(@dec _unused0: string) { return _unused } } new Foo().method('x')",
            None,
            FixKind::DangerousSuggestion,
        ),
        // TODO: support renaming destructuring and rest parameters, and generate
        // names for more `argsIgnorePattern` values.
        (
            "function foo({ unused }) {} foo()",
            "function foo({ unused }) {} foo()",
            None,
            FixKind::None,
        ),
        ("function foo([unused]) {} foo()", "function foo([unused]) {} foo()", None, FixKind::None),
        (
            "function foo(...unused) {} foo()",
            "function foo(...unused) {} foo()",
            None,
            FixKind::None,
        ),
        (
            "function foo(unused) {} foo()",
            "function foo(unused) {} foo()",
            Some(json!([{ "argsIgnorePattern": "^ignored" }])),
            FixKind::None,
        ),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail).expect_fix(fix).test();
}

#[test]
fn test_type_parameter_remove_fix() {
    let pass: Vec<(&str, Option<serde_json::Value>)> = vec![];
    let fail: Vec<(&str, Option<serde_json::Value>)> = vec![];
    let fix = vec![
        ("export type Foo<T> = {}", "export type Foo = {}", None, FixKind::DangerousSuggestion),
        (
            "export function foo<T>() {}",
            "export function foo() {}",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "export const foo = <T,>() => {}",
            "export const foo = () => {}",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "export class Foo { bar<T>() {} }",
            "export class Foo { bar() {} }",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "export function foo<T, U>(u: U) { return u }",
            "export function foo<U>(u: U) { return u }",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "export function foo<T, U>(t: T) { return t }",
            "export function foo<T>(t: T) { return t }",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "export function foo<T, U, V>(t: T, v: V) { return [t, v] }",
            "export function foo<T, V>(t: T, v: V) { return [t, v] }",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "export type Foo<T, U,> = T",
            "export type Foo<T,> = T",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "export type Foo<T extends string = 'a'> = {}",
            "export type Foo = {}",
            None,
            FixKind::DangerousSuggestion,
        ),
        // `infer` type parameters can't simply be removed
        (
            "export type F<T> = T extends Array<infer R> ? string : never",
            "export type F<T> = T extends Array<infer R> ? string : never",
            None,
            FixKind::None,
        ),
        // interfaces and classes can merge with other declarations, which must
        // all declare identical type parameters
        ("export interface Foo<T> {}", "export interface Foo<T> {}", None, FixKind::None),
        ("export class Foo<T> {}", "export class Foo<T> {}", None, FixKind::None),
        (
            "export type Foo<T> = {}",
            "export type Foo<T> = {}",
            Some(json!([{ "fix": { "variables": "off" } }])),
            FixKind::None,
        ),
        // removing a type parameter is dangerous, so it is not applied as a safe fix
        (
            "export type Foo<T> = {}",
            "export type Foo<T> = {}",
            Some(json!([{ "fix": { "variables": "safe-fix" } }])),
            FixKind::SafeFix,
        ),
        (
            "export type Foo<T> = {}",
            "export type Foo = {}",
            Some(json!([{ "fix": { "variables": "fix" } }])),
            FixKind::DangerousFix,
        ),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .expect_fix(fix)
        .change_rule_path_extension("ts")
        .test();
}

#[test]
fn test_type_parameter_remove_arrow_fix() {
    for extension in ["ts", "tsx", "mts", "cts"] {
        let fix = vec![
            (
                "export const foo = <T, U>(t: T) => t",
                "export const foo = <T,>(t: T) => t",
                None,
                FixKind::DangerousSuggestion,
            ),
            (
                "export const foo = <U, T>(t: T) => t",
                "export const foo = <T,>(t: T) => t",
                None,
                FixKind::DangerousSuggestion,
            ),
            (
                "export const foo = <T, U,>(t: T) => t",
                "export const foo = <T,>(t: T) => t",
                None,
                FixKind::DangerousSuggestion,
            ),
            (
                "export const foo = <U, T,>(t: T) => t",
                "export const foo = <T,>(t: T) => t",
                None,
                FixKind::DangerousSuggestion,
            ),
            (
                "export const foo = <T, U /* , */>(t: T) => t",
                "export const foo = <T /* , */,>(t: T) => t",
                None,
                FixKind::DangerousSuggestion,
            ),
        ];

        Tester::new::<&str>(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, vec![], vec![])
            .expect_fix(fix)
            .change_rule_path_extension(extension)
            .test();
    }
}

#[test]
fn test_enums() {
    let pass = vec![
        "export enum Foo { A, B }",
        "enum Foo { A }\nconsole.log(Foo.A)",
        "enum Foo { A, B }\n export { Foo }",
    ];

    let fail = vec!["enum Foo { A }"];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-enums")
        .test_and_snapshot();
}

#[test]
fn test_classes() {
    let pass = vec![
        "
        export class Foo {
            public a = 4;
            private b;
        }
        ",
        // TS constructor property definitions
        "export class Foo { constructor(public a) {} }",
        "export class Foo { constructor(private a) {} }",
        "export class Foo { constructor(protected a) {} }",
        "export class Foo { constructor(readonly a) {} }",
        "export class Foo extends Bar { constructor(override a) {} }",
        "export class Foo { constructor(public readonly a) {} }",
        // note: abstract doesn't count, but that's a parse error
        // setters can have unused methods
        "export class Foo { set foo(value) { } }",
        "export class Foo { public set foo(value) { } }",
        "
        class Foo { }
        class Bar extends Foo {}
        console.log(new Bar());
        ",
        "
        export abstract class Foo {
            public abstract bar(a: number): string;
        }
        ",
        "var Foo = class Foo {}; new Foo();",
        // override methods must have the same signature as their parent and so
        // any unused parameters in them are allowed
        "
        class Foo {
            public method(a: number, b: number): number {
                return a + b;
            }
        }
        class Bar extends Foo {
            public override method(a: number, b: number): number {
                return a;
            }
        }
        new Bar();
        ",
        // Variables used in class property initializers should not be marked as unused
        "let a = 0; class A { c = a++ } new A()",
        "let a = 0; class A { c = a } new A()",
        "let a = 0; class A { c = a + 1 } new A()",
        "let a = 0, b = 1; class A { c = a; d = b++ } new A()",
    ];

    let fail = vec![
        // no modifier = no property
        "export class Foo { constructor(a: number) {} }",
        // not a setter
        "export class Foo { set(value) { } }",
        "
        export abstract class Foo {
            public bar(a: number): string {}
        }
        ",
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-classes")
        .test_and_snapshot();
}

#[test]
fn test_namespaces() {
    let pass = vec![
        "export namespace N {}",
        "namespace N { export function foo() {} }\nconsole.log(N.foo());",
        "export namespace N { export function foo() {} }",
        "export namespace N { export const foo = 1 }",
        "
        export namespace N {
            export function foo() {
                bar()
            }
            function bar() {}
        }
        ",
        "declare global {}",
        "declare global { interface Window {} }",
        "
        declare global {
            namespace jest {
                interface Matcher {
                    someCustomMatcher(): void
                }
            }
        }
        ",
        "
        declare global {
            const x: number;
        }
        ",
        "
        interface Foo {}
        namespace Foo { export const a = {}; }
        const foo: Foo = Foo.a
        console.log(foo)
        ",
        "
        export declare namespace Foo {
            type foo = 123;
        }
        ",
        "export declare namespace Foo { interface Bar { baz: string; } }",
        "
        declare namespace Foo { type foo = 123; }
        export { Foo }
        ",
        "declare module 'tsdown' { function bar(): void; }",
        "
        declare module 'vitest' {
            interface Matchers<T> {
                toBeFoo(value: unknown): unknown;
            }
        }
        ",
        "
        export namespace editor.multiplayer {
          export type AwarenessPayload = { d: any; };
        }
        export namespace editor.internal.export_settings {
          export type Format = 'png' | 'svg';
        }
        ",
    ];

    let fail = vec![
        "namespace N {}",
        "export namespace N { function foo() }",
        "
        export namespace NonAmbientModuleDeclaration {
            export interface Matchers<T> extends MatcherOverride {
                toBeFoo(value: unknown): unknown;
            }
        }
        ",
        "declare module 'bun:test' { type Matchers2<T> = {} }",
        "declare module 'bun:test' { class MyClass<T> {} }",
        "export namespace N { namespace Inner {} }",
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-namespaces")
        .test_and_snapshot();
}

#[test]
fn test_type_aliases() {
    let pass = vec![
        "type Foo = string; export default Foo;",
        "const a = { hello: 'world' }; export type a = typeof a;",
    ];

    let fail = vec![
        // usages within own declaration do not count
        "type Foo = Foo",
        "type Foo = Array<Foo>",
        "type Unbox<B> = B extends Box<infer R> ? Unbox<R> : B",
        "export type F<T> = T extends infer R ? /* R not used */ string : never",
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-type-aliases")
        .test_and_snapshot();
}

#[test]
fn test_type_references() {
    let pass = vec![
        "type A = number; export type B = Array<A>;",
        "
        type A = number;
        type B<T> = T;
        export type C = B<A>;
        ",
        "
        type A<T> = T;
        type B<T> = T;
        export type C = B<A<number>>;
        ",
        "const x: number = 1; function foo(): typeof x { return x }; foo()",
        // ---
        "type T = number; console.log(3 as T);",
        "type T = number; console.log(((3) as T));",
        "type T = Record<string, any>; console.log({} as Readonly<T>)",
        // https://github.com/oxc-project/oxc/issues/4494
        "
        import type { mySchema } from './my-schema';
        function test(arg: ReturnType<typeof mySchema>) {
            arg;
        }
        test('');
        ",
        // https://github.com/oxc-project/oxc/pull/4445#issuecomment-2254122889
        "
        type PermissionValues<T> = {
            [K in keyof T]: T[K] extends object ? PermissionValues<T[K]> : T[K];
        }[keyof T];

        export type ApiPermission = PermissionValues<typeof API_PERMISSIONS>;

        export const API_PERMISSIONS = {} as const;
        ",
        "
        type Foo = 'foo' | 'bar';
        export class Bar {
            accessor x: Foo
            accessor y!: Foo
        }
        ",
        "import { foo } from 'bar'; export type K = typeof foo",
    ];

    let fail = vec![
        // Type aliases
        "type T = number; function foo<T>(a: T): T { return a as T }; foo(1)",
        "type A = number; type B<A> = A; console.log(3 as B<3>)",
        "type T = { foo: T }",
        "type T = { foo?: T | undefined }",
        "type A<T> = { foo: T extends Array<infer R> ? A<R> : T }",
        "type T = { foo(): T }",
        // Type references on class symbols within that classes' definition is
        // not considered used
        "class Foo {
            private _inner: Foo | undefined;
        }",
        "class Foo {
            _inner: any;
            constructor(other: Foo);
            constructor(somethingElse: any) {
                this._inner = somethingElse;
            }
        }",
        "class LinkedList<T> {
            #next?: LinkedList<T>;
            public append(other: LinkedList<T>) {
                this.#next = other;
            }
        }",
        "class LinkedList<T> {
            #next?: LinkedList<T>;
            public nextUnchecked(): LinkedList<T> {
                return <LinkedList<T>>this.#next!;
            }
        }",
        // FIXME: ambient classes declared using `declare` are not bound by
        // semantic's binder.
        // https://github.com/oxc-project/oxc/blob/a9260cf6d1b83917c7a61b25cabd2d40858b0fff/crates/oxc_semantic/src/binder.rs#L105
        // "declare class LinkedList<T> {
        //     next(): LinkedList<T> | undefined;
        // }"

        // Same is true for interfaces
        "interface LinkedList<T> { next: LinkedList<T> | undefined }",
        "function foo(): typeof foo { }",
        "function foo(): typeof foo { return foo }",
        // https://github.com/oxc-project/oxc/issues/22367
        "export function foo(a: unknown): a is string { return true }",
        "export const foo = (a: unknown): a is string => true",
        "function assertString(a: unknown): asserts a is string {} assertString('')",
        "function assertDefined(a: unknown): asserts a {} assertDefined('')",
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-type-references")
        .change_rule_path_extension("ts")
        .test_and_snapshot();
}

#[test]
fn test_ts_in_assignment() {
    let pass = vec![
        r"export const onClick = (value, key) => {
             const obj: Record<string, string> = {};
             (obj[key] as any) = value;
        }",
        r"export const onClick = (value, key) => {
             const obj: Record<string, string> = {};
             (obj[key] satisfies any) = value;
        }",
        r"export const onClick = (value, key) => {
             const obj: Record<string, string> = {};
             (obj[key]!) = value;
        }",
    ];
    let fail = vec![];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-assignment-ts")
        .test();
}

#[test]
fn test_loops() {
    let pass: Vec<&str> = vec![
        "for (let len = 10; len-- > 0;) {}",
        "for (let len = 10; len < 0; len++) {}",
        "for (let len = 10; len;) {}",
        "for (let len = 10;; len++) {}",
        "for (let len = 10; len < 0; len += 1) {}",
        "for (const _unused of []) {}",
        "export function f(rows) { let x; for (x of rows) return; }",
    ];

    let fail: Vec<&str> = vec![
        "for (let len = 10;;) {}",
        "export function f(rows) { let x; for ([x] of rows) return; }",
        "export function f(rows) { let x; for ({ x } of rows) return; }",
    ];
    let fix = vec![
        ("for (const unused of arr) {}", "for (const _unused of arr) {}"),
        ("for (const unused in arr) {}", "for (const _unused in arr) {}"),
        (
            "for (const foo of arr) { console.log(foo); const unused = 1; }",
            "for (const foo of arr) { console.log(foo);  }",
        ),
        ("for (let len = 10;;) {}", "for (;;) {}"),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail).expect_fix(fix).test();
}

#[test]
fn test_report_vars_only_used_as_types() {
    let pass = vec![
        ("const foo = 123; export type Foo = typeof foo;", None),
        (
            "const foo = 123; export type Foo = typeof foo;",
            Some(json!([{ "reportVarsOnlyUsedAsTypes": false, "varsIgnorePattern": "^_" }])),
        ),
        (
            "export const foo = 123; export type Foo = typeof foo;",
            Some(json!([{ "reportVarsOnlyUsedAsTypes": true, "varsIgnorePattern": "^_" }])),
        ),
    ];

    let fail = vec![
        (
            "const foo = 123; export type Foo = typeof foo;",
            Some(json!([{ "reportVarsOnlyUsedAsTypes": true, "varsIgnorePattern": "^_" }])),
        ),
        ("function foo(): typeof foo {}", None),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .test();
}

#[test]
fn test_should_run() {
    let pass = vec![
        (
            r#"<script setup lang="ts"> import * as vue from 'vue' </script>"#,
            None,
            None,
            Some(PathBuf::from("src/foo/bar.vue")),
        ),
        (
            r"---
import Welcome from '../components/Welcome.astro';
import Layout from '../layouts/Layout.astro';
---
<Layout>
	<Welcome />
</Layout>",
            None,
            None,
            Some(PathBuf::from("src/foo/bar.astro")),
        ),
        (
            r"<script>
	            import Nested from './Nested.svelte';
            </script>
            <Nested answer={42} />",
            None,
            None,
            Some(PathBuf::from("src/foo/bar.svelte")),
        ),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, vec![])
        .intentionally_allow_no_fix_tests()
        .test();
}

#[test]
fn test_jsx_non_ascii() {
    // Test that non-ASCII component names (e.g., Korean characters) are correctly recognized
    // as references in JSX, ensuring they don't trigger false positives for unused variables.
    // Non-ASCII identifiers are always treated as component references in JSX.
    let pass = vec![
        ("const 테스트 = () => <div>Hello</div>; <테스트 />;"),
        ("const $foo = () => <div>Hello</div>; <$foo />;"),
        ("const _foo = () => <div>Hello</div>; <_foo />;"),
    ];
    let fail = vec![("const foo = () => <div>Hello</div>; <foo />;")];
    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .test();
}

#[test]
fn test_ignore() {
    let pass = vec![
        ("arr.map(({ x, ...rest }) => rest)", Some(json!([{ "ignoreRestSiblings": true }]))),
        (
            "arr.map(({ x, ...rest }) => rest)",
            Some(json!([{ "ignoreRestSiblings": true, "reportUsedIgnorePattern": false }])),
        ),
        // using an unpacked property does not count as an illegal usage of ignored symbol
        (
            "arr.map(({ x, ...rest }) => ({ x, ...rest }))",
            Some(json!([{ "ignoreRestSiblings": true, "reportUsedIgnorePattern": true }])),
        ),
        ("const { x: _x, y } = obj; console.log(y)", Some(json!([{ "varsIgnorePattern": "^_" }]))),
        (
            "const { a: { b: [c, _d] }, ...rest } = obj; console.log(c, rest);",
            Some(
                json!([{ "ignoreRestSiblings": true, "reportUsedIgnorePattern": true, "destructuredArrayIgnorePattern": "^_" }]),
            ),
        ),
        // matches argsIgnorePattern, not varsIgnorePattern
        (
            "const [a, _b] = arr; console.log(a, _b)",
            Some(json!([{ "reportUsedIgnorePattern": true, "argsIgnorePattern": "^_" }])),
        ),
        // property name matches ignore pattern; bound name does not
        (
            "const { _x: x, y } = obj; console.log(x, y)",
            Some(json!([{ "reportUsedIgnorePattern": true, "varsIgnorePattern": "^_" }])),
        ),
        (
            "arr.map(({ x, ...rest }) => rest)",
            Some(
                json!([{ "ignoreRestSiblings": true, "reportUsedIgnorePattern": true, "varsIgnorePattern": "^_" }]),
            ),
        ),
        ("const _x = 1;", Some(json!([{ "varsIgnorePattern": "^_" }]))),
        ("function foo(_bar) {}; foo()", Some(json!([{ "argsIgnorePattern": "^_" }]))),
        (
            "const [a, _b] = arr; console.log(a)",
            Some(json!([{ "destructuredArrayIgnorePattern": "^_" }])),
        ),
        (
            "const { x: _x, ...rest } = obj; console.log(rest)",
            Some(
                json!([{ "ignoreRestSiblings": true, "reportUsedIgnorePattern": true, "varsIgnorePattern": "^_" }]),
            ),
        ),
        // top-level var matches default _ prefix and is used — but reportUsedIgnorePattern
        // only fires when varsIgnorePattern is explicitly set, not the default prefix
        ("const _x = 1; console.log(_x)", Some(json!([{ "reportUsedIgnorePattern": true }]))),
        // exporting a declaration does not use it
        (
            "export const _api = 1;",
            Some(json!([{ "varsIgnorePattern": "^_", "reportUsedIgnorePattern": true }])),
        ),
        (
            "export function _api() {}",
            Some(json!([{ "varsIgnorePattern": "^_", "reportUsedIgnorePattern": true }])),
        ),
    ];

    let fail = vec![
        // not a rest sibling
        ("const { x, y } = obj; console.log(y)", Some(json!([{ "ignoreRestSiblings": true }]))),
        (
            "function _foo() {} _foo()",
            Some(json!([{ "reportUsedIgnorePattern": true, "varsIgnorePattern": "^_" }])),
        ),
        // getting ignored both by ignoreRestSiblings and ignore pattern counts as used ignore pattern
        (
            "const { x: _x, ...rest } = obj; console.log(_x, rest)",
            Some(
                json!([{ "ignoreRestSiblings": true, "reportUsedIgnorePattern": true, "varsIgnorePattern": "^_" }]),
            ),
        ),
        // rest sibling also matches argsIgnorePattern and is used
        (
            "arr.map(({ x: _x, ...rest }) => ({ x: _x, ...rest }))",
            Some(
                json!([{ "ignoreRestSiblings": true, "reportUsedIgnorePattern": true, "argsIgnorePattern": "^_" }]),
            ),
        ),
        // ignoreRestSiblings does not apply to unpacked arrays
        (
            "const { a: { b: [c, unused], ...rest } } = obj; console.log(c, rest);",
            Some(json!([{ "ignoreRestSiblings": true }])),
        ),
        (
            "const { a: { b: [_c], ...rest } } = obj; console.log(_c, rest);",
            Some(
                json!([{ "ignoreRestSiblings": true, "reportUsedIgnorePattern": true, "destructuredArrayIgnorePattern": "^_" }]),
            ),
        ),
        (
            "const [a, _b] = arr; console.log(a, _b)",
            Some(
                json!([{ "reportUsedIgnorePattern": true, "destructuredArrayIgnorePattern": "^_" }]),
            ),
        ),
        (
            "function foo(_bar) { return _bar; } foo(1)",
            Some(json!([{ "reportUsedIgnorePattern": true, "argsIgnorePattern": "^_" }])),
        ),
        (
            "try { foo() } catch (_err) { console.error(_err) }",
            Some(json!([{ "reportUsedIgnorePattern": true, "caughtErrorsIgnorePattern": "^_" }])),
        ),
        (
            "export const _api = 1; console.log(_api);",
            Some(json!([{ "varsIgnorePattern": "^_", "reportUsedIgnorePattern": true }])),
        ),
        (
            "const _api = 1; export { _api };",
            Some(json!([{ "varsIgnorePattern": "^_", "reportUsedIgnorePattern": true }])),
        ),
        // a defaulted element is not a direct array destructure
        (
            "const [_a = 0, b] = arr; console.log(b)",
            Some(json!([{ "destructuredArrayIgnorePattern": "^_" }])),
        ),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .with_snapshot_suffix("oxc-ignore")
        .test_and_snapshot();
}

#[test]
fn test_ambient_export_modifiers() {
    let pass = vec![
        (
            r"
            export {};
            declare module 'some-package' {
                interface ImplicitlyExportedInterface { addedProperty?: string; }
                export interface ExplicitlyExportedInterface { otherProperty?: string; }
            }
            ",
            None,
        ),
        (
            r"
            export {};
            declare module 'some-package' {
                interface ImplicitlyExportedInterface { addedProperty?: string; }
            }
            ",
            None,
        ),
        (
            r"
            export {};
            declare namespace NS {
                interface ImplicitlyExportedInterface { addedProperty?: string; }
                export interface ExplicitlyExportedInterface { otherProperty?: string; }
            }
            ",
            None,
        ),
    ];
    let fail = vec![
        (
            r"
            export {};
            declare module 'some-package' {
                interface ImplicitlyExportedInterface { addedProperty?: string; }
                export {};
            }
            ",
            None,
        ),
        (
            r"
            export {};
            declare module 'some-package' {
                interface ImplicitlyExportedInterface { addedProperty?: string; }
                export = Assigned;
            }
            declare const Assigned: unknown;
            ",
            None,
        ),
        ("interface LocalUnused {}", None),
    ];
    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .change_rule_path_extension("ts")
        .test();
}

#[test]
fn test_remove_array_element_before_rest() {
    let fix = vec![(
        "const [used, unused, ...rest] = [1, 2, 3]; console.log(used, rest);",
        "const [used, ,...rest] = [1, 2, 3]; console.log(used, rest);",
        None,
        FixKind::DangerousSuggestion,
    )];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, Vec::<&str>::new(), vec![])
        .expect_fix(fix)
        .test();
}

#[test]
fn removing_an_import_preserves_comments_before_the_separator() {
    let fix = vec![
        (
            "import {unused /* comment */, used} from \"m\"; console.log(used);",
            "import { /* comment */ used} from \"m\"; console.log(used);",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "import {used, unused /* , */, other} from \"m\"; console.log(used, other);",
            "import {used,  /* , */ other} from \"m\"; console.log(used, other);",
            None,
            FixKind::DangerousSuggestion,
        ),
        (
            "import {unused // comment\n, used} from \"m\"; console.log(used);",
            "import { // comment\n used} from \"m\"; console.log(used);",
            None,
            FixKind::DangerousSuggestion,
        ),
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, Vec::<&str>::new(), Vec::<&str>::new())
        .expect_fix(fix)
        .test();
}

#[test]
fn test_root_exports_do_not_export_namespace_bindings() {
    let pass = vec![
        "export const value = 1; export namespace NS { export const value = 2; }",
        "const value = 1; export { value as renamed }; export namespace NS { export const value = 2; }",
        "export const value = 1; export namespace NS { const value = 2; export const used = value; }",
    ];
    let fail = vec![
        "export const value = 1; export namespace NS { const value = 2; }",
        "const value = 1; export { value as renamed }; export namespace NS { const value = 2; }",
        "export const value = 1; export namespace NS { export namespace Inner { const value = 2; } }",
    ];
    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .test();
}

#[test]
fn consumed_update_values_are_usages() {
    let pass = vec![
        "let a = 0; new Foo(a++);",
        "const a = 0; new Foo(a++);",
        "const a = 0; new Foo((0, a++));",
        "const a = class {}; new (a ??= Fallback)();",
        "let a = class {}; new (a ??= Fallback)();",
        "let a = class {}; (new (a ||= Fallback)(), 0);",
        "let a = 0; switch (value) { case a++: break; }",
        "let a = 0; switch (value) { case (a = a + 1): break; }",
        "let a = 0; (a++).toString();",
        "let a = 0; ((a++).toString, 0);",
        "let a = 0; (a = a + 1).toString();",
        "class C { #value; next = this; static f() { let a = new C(); ((a = a.next).#value, 0); } } C.f();",
        "let a = 0; (a++ && foo(), 0);",
        "let a = 0; (a++ || foo(), 0);",
        "let a = 0; (a++ ?? foo(), 0);",
        "let a = 0; (object[a++], 0);",
        "let a = 0; (object[a = a + 1], 0);",
        "let a = 0; (a++ ? foo() : bar(), 0);",
        "let a = 0; object[a++];",
        "let a = 0; switch (a++) {}",
        "let a = 0; a++ ? foo() : bar();",
        "let a = 0; a++ && foo();",
        "let a = 0; a++ || foo();",
        "let a = 0; a++ ?? foo();",
        "let a = 0; new Foo(a = a + 1);",
        "let a = 0; object[a = a + 1];",
    ];
    let fail = vec![
        "let a = 0; a++;",
        "let a = 0; (a++, 0);",
        "let a = 0; (a++, 0) && foo();",
        "let a = 0; flag && a++;",
        "let a = 0; (a++, 0).toString();",
        "let a = 0; ((a++, 0).toString, 0);",
        "let a = 0; a = (a++).toString();",
        "let a = 0; (flag && a++, 0);",
        "let a = 0; ((a++, 0) && foo(), 0);",
        "let a = 0; (object[(a++, 0)], 0);",
        "let a = 0; flag || a++;",
        "let a = 0; flag ?? a++;",
        "let a = 0; flag ? a++ : foo();",
        "let a = 0; flag ? foo() : a++;",
        "let a = 0; new Foo((a++, 0));",
        "const a = 0; new Foo((a++, 0));",
        "const a = 0; new Foo(((a++, 0), 1));",
        "const a = class {}; new (a ??= Fallback, Other)();",
        "let a = class {}; new (a ??= Fallback, Other)();",
        "let a = 0; switch (value) { case (a++, 0): break; }",
        "let a = 0; switch (value) { case 0: a++; break; }",
        "let a = 0; object[(a++, 0)];",
        "let a = 0; switch ((a++, 0)) {}",
        // Consuming an intermediate value does not make an outer self-assignment used.
        "let a = 0; a = a || 1;",
        "let a = 0; a = a ? 1 : 2;",
        "let a = 0; a = a++ || 1;",
        "let a = 0; a = object[a++];",
    ];

    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .test();
}

#[test]
fn ignore_patterns_in_array_rest() {
    let array_options = Some(json!([{ "destructuredArrayIgnorePattern": "^_" }]));
    let object_options = Some(json!([{ "ignoreRestSiblings": true }]));
    let pass = vec![
        ("const [...[_rest]] = items;", array_options.clone()),
        ("function f([...[_rest]]) {} f();", array_options.clone()),
        ("const [...{length, ...rest}] = items; use(rest);", object_options.clone()),
    ];
    let fail = vec![
        // A rest identifier itself is not an array element covered by this option.
        ("const [..._rest] = items;", array_options.clone()),
        ("const [...[rest]] = items;", array_options),
        ("const [...{length}] = items;", object_options),
    ];
    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .test();
}

#[test]
fn disabled_arguments_do_not_report_used_ignore_patterns() {
    let options = Some(json!([{
        "args": "none", "argsIgnorePattern": "^_", "reportUsedIgnorePattern": true
    }]));
    let pass = vec![
        ("function f(_a) { return _a; } f();", options.clone()),
        ("function f(..._args) { return _args; } f();", options.clone()),
        ("function f({_a}) { return _a; } f();", options.clone()),
        ("function f([_a]) { return _a; } f();", options),
    ];
    let fail = vec![
        (
            "function f([_a]) { return _a; } f();",
            Some(json!([{
                "args": "none", "destructuredArrayIgnorePattern": "^_",
                "reportUsedIgnorePattern": true
            }])),
        ),
        (
            "function f(...[_a]) { return _a; } f();",
            Some(json!([{
                "args": "none", "argsIgnorePattern": "^_",
                "destructuredArrayIgnorePattern": "^_", "reportUsedIgnorePattern": true
            }])),
        ),
        (
            "function f(_a) { return _a; } f();",
            Some(json!([{
                "args": "all", "argsIgnorePattern": "^_", "reportUsedIgnorePattern": true
            }])),
        ),
        (
            "const _a = 1; use(_a);",
            Some(json!([{
                "args": "none", "varsIgnorePattern": "^_", "reportUsedIgnorePattern": true
            }])),
        ),
    ];
    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .intentionally_allow_no_fix_tests()
        .test();
}

#[test]
fn test_html() {
    let pass = vec![
        "<script>const x = 1;</script><script>use(x);</script>",
        r#"<script>function f() {}</script><button onclick="f()">"#,
    ];
    let fail = vec![
        "<script>function f() { const x = 1; }</script>",
        "<script type=module>const x = 1;</script>",
    ];
    Tester::new(NoUnusedVars::NAME, NoUnusedVars::PLUGIN, pass, fail)
        .change_rule_path("test.html")
        .expect_fix(vec![(
            "<script type=module>const x = 1;</script>",
            "<script type=module></script>",
            None,
            FixKind::DangerousSuggestion,
        )])
        .test();
}
