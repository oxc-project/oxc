use crate::{
    test_idempotency, test_idempotency_options,
    tester::{test, test_options, test_same, test_ts, test_unambiguous, test_with_parse_options},
};

#[test]
fn test_comments_preserved_once_and_idempotent() {
    use oxc_allocator::Allocator;
    use oxc_codegen::Codegen;
    use oxc_parser::{ParseOptions, Source};
    use oxc_span::SourceType;

    fn print_and_collect_comments(
        source: &str,
        minify: bool,
        preserve_parens: bool,
    ) -> (String, Vec<&str>) {
        let allocator = Allocator::default();
        let ret = Source::from_str(source, SourceType::tsx(), &allocator)
            .parse_with_options(ParseOptions { preserve_parens, ..ParseOptions::default() });
        assert!(ret.diagnostics.is_empty(), "Invalid source: {source}");
        let mut comments: Vec<_> =
            ret.program.comments.iter().map(|comment| comment.span.source_text(source)).collect();
        comments.sort_unstable();
        let mut options = crate::default_options();
        options.minify = minify;
        let code = Codegen::new().with_options(options).build(&ret.program).code;
        (code, comments)
    }

    for source in [
        "const o = { x: (x /* trailing */) };",
        "const o = { x: ((/* leading */ x)) };",
        "const o = { x: ((x) // trailing\n) };",
        "export type A = number; /** @deprecated */\nexport type B = string;",
        "export /* keep */ default /* value */ 1; // trailing",
        "import { a // a\n as // b\n b // c\n} from // source\n'm' // end\n;",
        "export { x /* local */ as /* alias */ x } from 'm';",
        "import foo from 'm' with { type: // value\n'json' // entry\n};",
        "\"use strict\" /* a */; /* b */\n(\"use strict\"); // end\nfoo();",
        "function f() { \"use strict\" // note\n; // after\n return 1; }",
        "((\"text\" /* inner */) /* outer */); foo();",
        "if (x) {} // a\nelse /* b */ if (y) {}",
        "if (x); else if /** keep */ (y);",
        "if (x) {} else if // keep\n(y) {}",
        "if (x) {} else /* a */ if /* b */ (y) {} else if /* c */ (z) {}",
        "if (x) /* a */ ; /* b */ else /* c */ ;",
        "do /* empty */ ; // next\nwhile (x);",
        "try {} // a\ncatch (e // b\n) {} // c\nfinally {}",
        "for (let i = 0; i // test\n; i++ // update\n) {}",
        "using /*! a */ /*! b */ x = f();",
        "await using /* a */ /*! b */ x = f();",
        "for (using /*! a */ /*! b */ x of xs) {}",
        "for (await /*! a */ /*! b */ using /*! c */ /*! d */ x of xs) {}",
        "await /* a */ using x = f(); for (await /* b */ using /* c */ y of ys) {}",
        "const f = async /* keep */ function () {};",
        "const f = async /* a */ function // b\n* g() {};",
        "const f = function /* keep */ * () {};",
        "const x = import /* a */ . /* b */ meta;",
        "function f() { return new.// keep\ntarget; }",
        "const o = { get /* open */ [/* key */ k /* end */] /* params */ () {} };",
        "const a = [.../* spread */ xs, /* end */];",
        "[a, (/* before */ b, c /* after */), d];",
        "[(// before\na, b // after\n)];",
        "tag`${/* a */ (/* b */ x /* c */) /* d */}text${// e\n(y) // f\n}`;",
        "([a = `${/* before */ (x) /* after */}`] = arr);",
        "const t = tag /* tag */ `value = ${x /* inner */}`;",
        "(x // trailing\n)++;",
        "++ /* outer */ (/* before */ x /* after */);",
        "(/* before */ obj[k] /* after */) /* outer */ --;",
        "function f() { return (// before\nx)++; }",
        "((x) // after\n)++;",
        "const [\n/* one */\nx\n/* two */,\n/* three */\n] /* four */ = [];",
        "const { x, // tail\n} = obj;",
        "function f(x, // tail\n) // body\n{}",
        "class /* a */ C // b\n extends /* c */ (/* d */ B) // e\n {}",
        "class C extends (/* inside */ B) {}",
        "function f(){return class C extends // keep\n(B) {}}",
        "function f(){throw class // keep\nextends B {}}",
        "function* f(){yield class // keep\nextends B {}}",
        "a / (class extends /* keep */ (B) {});",
        "(/* a */ class /* body */ { @d // b\n @e /* c */ #x = /* d */ 1; });",
        "class C { constructor(@d /* a */ public /* b */ readonly x: X, @e // c\n ...xs: X[]) {} }",
        "class C { static // a\n readonly [x] // b\n = 1; public /* c */ readonly y? /* d */; }",
        "class C { @d /* a */ accessor x /* b */ = /* c */ y /* d */; }",
        "function f() { return (a + (b // c\n)); }",
        "class C { #x; f(b) { return #x in ((b) // c\n); } }",
        "class C { #x; f(b) { return #x in (b /* c */) && b; } }",
        "class C { static async /* a */ * /* b */ m /* c */(arg /* d */) /* e */ {} }",
        "class C { async * // keep\n [k]() { await f(); } }",
        "class C { async /* a */ * // b\n m() {} }",
        "class C { static // keep\n readonly [k: string]: number; }",
        "class C { x = 1; @dec static async * // before\n [k] /* after */() {} }",
        "class C { /* leading */ async * // before\n [k]() {} }",
        "class C { static // before\n readonly /* inline */ [k: string]: number; }",
        "({ x /* key */: y /* name */ = /* value */ 1, ...rest /* last */ } = obj);",
        "'use strict'; var _defer; /* istanbul ignore file */\nif (next) run();",
        "foo(); // v8 ignore file\nbar();",
        "switch (x) { case 1: a(); b(); // fall through\ndefault: c(); // last\n}",
        "/*0*/async /*1*/ function /*2*/ * /*3*/foo(/*4*/ a /*5*/, /*6*/) /*7*/ { /*8*/ }",
        "/* same */ /* same */",
        "const a = [,, /* hole */, /* last */];",
        "[/* first */, // second\n,];",
        "[, /* first */, // second\n];",
        "[a, /* first */, // second\nb];",
        "a / /* @__PURE__ */ fn();",
        "(/* target */ obj[k] /* inner */) /* left */ += /* right */ (y /* value */);",
        "(x) // left\n= y;",
        "function f() { return (// target\nx) = y; }",
        "const x = a // test\n? /* yes */ b // then\n: /* no */ c;",
        "a /* first */, /* second */ b, // b\nc;",
        "((/* left */ a && b /* inner */) /* outer */) || /* right */ c;",
        "(x = y) /* a */ + // b\nz;",
        "a / /* a */ (// b\nb + c);",
        "function* f() { yield /* a */ * // b\ny; }",
        "function* f() { yield /* a */ (// b\nx); }",
        "type T = /* a */ (// b\nA & B) | C;",
        "type T = A | /* a */ ((// b\nB) & C);",
        "type T = (A & B) /* a */ | // b\nC;",
        "type T = (A | B) /* a */ & // b\nC;",
        "(/* left */ {}) + 1;",
        "const f = (/* fn */ function () {}) + x;",
        "class C { #x; test(o) { return #x /* key */ in /* target */ o; } }",
        "async /*! a */ /*! b */ () => x;",
        "async /* a */ /*! b */ x => x;",
        "async (//line\nx) => x;",
        "(x,\n// keep\n) => x;",
        "async (x,\n//! keep\n) => x;",
        "(x,\n/* a\nb */\n) => x;",
        "(x,\n// first\n/* second */\n) => x;",
        "function f(){return /* before */ (() => 1);}",
        "function f(){return (// before\nx) /* after */;}",
        "function f(){throw (/* before */ x /* inner */) /* after */;}",
        "function* f(){yield* // before\n(x /* inner */); yield /* end */;}",
        "function* f(){yield* /* before */ (x, y);}",
        "function* f(){yield* (// before\nx, y);}",
        "function* f(){for (yield* /* before */ (x, y in z);;);}",
        "function* f(){for (yield* (x, (y in z /* keep */));;);}",
        "function* f(){(yield* (x, y /* inner */) /* outer */) + z;}",
        "function* f(){yield (/* before */ x, y);}",
        "function* f(){return yield (// before\nx /* inner */);}",
        "function f(){return (/* @__PURE__ */ // #__NO_SIDE_EFFECTS__\n(function(){})())}",
        "function f(){throw (/* @__NOINLINE__ */ // #__NO_SIDE_EFFECTS__\n(function(){})())}",
        "function* f(){yield (/* @__PURE__ */ // #__NO_SIDE_EFFECTS__\n(()=>1)())}",
        "function f(){return (// #__NO_SIDE_EFFECTS__\n() => {});}",
        "function f(){return (// #__NO_SIDE_EFFECTS__\nfunction() {})();}",
        "function f(){return (// #__KEY__\n\"x\") + 1;}",
        "function f(){return (// #__KEY__\n\"x\");}",
        "function* f(){yield (// line\nx); throw (// #__PURE__\n/* inner */ foo());}",
        "a = (b + c /* inner */) /* outer */ * d;",
        "(x = y /* keep */) + z;",
        "(x += y // keep\n) * z;",
        "const x = (/* inner */ a /* left */ + // right\nb) /* outer */;",
        "x // left\n= /* rhs */ (y /* inner */) // end\n;",
        "(/* before */ {x} = obj) /* after */;",
        "obj /* receiver */ ?.method(/* empty */); // trailing",
        "obj // receiver\n?. // name\nmethod // callee\n?.(// arg\nx // end\n);",
        "a?. // bracket\n[// key\nx // end\n] /* call */ (y);",
        "a?. /* gap */ (/* first */ a, /* second */ b);",
        "(a, b /* callee */)();",
        "(a, b // callee\n)?.();",
        "function f() { return (a, b /* callee */)(); }",
        "(a ? b : c /* callee */)();",
        "(a, b // tag\n)`x`;",
        "f((a, b /* first */), c);",
        "new // callee\nC // args\n();",
        "new /* callee */ C /* args */ (/* before */ ... /* spread */ items);",
        "function f() { return (// before\nfn /* after */)(); }",
        "(/* obj */ {}).m((/* arg */ x));",
        "f((x as T) /* end */);",
        "class C { #x; f() { return this?. /* name */ #x; } }",
        r#"require(/* path */ "m" /* end */);"#,
        r#"Object.defineProperty(/* obj */ exports, /* key */ "x", {});"#,
        r#"exports /* lhs */ [/* key */ "x" /* end */] = 1;"#,
        "type T = Box</* arg */ A | /* union */ B /* end */>;",
        "function f<const /* keep */ T>() {}",
        "class C<const /* a */ in /* b */ out /** c */ T> {}",
        "interface I<out /* keep */ T> {}",
        "type T<// a\nin /*! b */ out /* c */ U> = { x: U };",
        "type T</* a */ in /*! b */ out U> = {};",
        "type T<U,\n// keep\nin /* a */ out V> = {};",
        "type T<A, B,\n// keep\n> = B;",
        "type T<A,\n/* keep */\n> = A;",
        "function f<T, // first\n/* second */>() {}",
        "const f = <T,\n// keep\n>(x: T) => <A />;",
        "enum E { A,\n// keep\n}",
        "enum E { A, B = 1, // first\n/* second */ }",
        "enum E { A // first\n// second\n/* third */, B }",
        "type T = [A,\n/* keep */\n];",
        "type Z = [((U) // a\n)?];",
        "type Z = ((T) // a\n)[U];",
        "type Z = (string // a\n)[][K];",
        "type T = [a: A, b: B, // first\n/* second */];",
        "type M = { readonly /* bracket */ [/* key */ K in T]: V; /* end */ };",
        "const n /* count */: number /* units */ = 1;",
        "function f(x: T): x is /* a */ (U) { return true; }",
        "interface I { f(): this is /* a */ (U); }",
        "const f = (x: T): ((U // a\n)) => true;",
        "const f = (x: T): x is ((U // a\n)) => true;",
        "type Guard = (x /* input */: unknown) /* check */ => x is /* narrowed */ string;",
        "type Ctor = abstract /* a */ // b\nnew () => object;",
        "export declare /* fn */ function f(/* params */): void;",
        "export declare /* a */ abstract /* b */ class C {}",
        "export declare /* a */ const /* b */ enum E { X }",
        r#"export declare /* module */ module "m" with { /* attrs */ } {}"#,
        r#"declare module "m" with /* attrs */ { type: "css"; /* inside */ } /* end */;"#,
        "const x = value /* before */ as /* type */ T satisfies /* constraint */ U;",
        "const el = <Box /* attr */ id={/* value */ x}>{/* child */}</Box>;",
        "<A>{(/* before */ a, b /* after */)}</A>;",
        "<A value={(// before\na, b // after\n)} />;",
        "<A {...(/* props */ a, b)}>{...(c, d /* children */)}</A>;",
        "<Foo // name\n id={x} /* last */ />;",
        "< /* open */ >< /* name */ Foo a /* key */= /* value */ {x /* end */} /></ /* close */ >;",
    ] {
        for preserve_parens in [true, false] {
            for minify in [false, true] {
                let (first, original) = print_and_collect_comments(source, minify, preserve_parens);
                let (second, printed) = print_and_collect_comments(&first, minify, preserve_parens);
                assert_eq!(
                    printed, original,
                    "{source}\n{first}\nminify={minify} preserve_parens={preserve_parens}"
                );
                assert_eq!(
                    first, second,
                    "{source}\nminify={minify} preserve_parens={preserve_parens}"
                );
            }
        }
    }
    test("function f(){return (// c\nx);}", "function f() {\n\treturn (\n\t// c\n\tx);\n}\n");
    test("export /* keep */ default 1; // trailing", "/* keep */ export default 1; // trailing\n");
}

#[test]
fn inline_jsdoc() {
    for (source, expected) in [
        (
            "a(); b(); /** @type {T} */ let c=x; d();",
            "a();\nb(); /** @type {T} */ let c = x;\nd();\n",
        ),
        (
            "const o={a:1, /** @type {T} */ b:x,c:2};",
            "const o = {\n\ta: 1, /** @type {T} */ b: x,\n\tc: 2\n};\n",
        ),
        (
            "'use strict'; /** @type {T} */ let a=x;",
            "\"use strict\"; /** @type {T} */ let a = x;\n",
        ),
        ("const p=1;/** @type {T} */ let a=x;", "const p = 1; /** @type {T} */ let a = x;\n"),
        ("const p=1;\n/** @type {T} */ let a=x;", "const p = 1;\n/** @type {T} */ let a = x;\n"),
        ("class A { /** @type {T} */ a=x; }", "class A { /** @type {T} */ a = x;\n}\n"),
        ("class A {\n/** @type {T} */ a=x; }", "class A {\n\t/** @type {T} */ a = x;\n}\n"),
        (
            "const o={ /** @type {T} */\n a:x,b:1 };",
            "const o = { /** @type {T} */\n\ta: x,\n\tb: 1\n};\n",
        ),
        (
            "function f(){ /** @type {T} */ let a=x; }",
            "function f() { /** @type {T} */ let a = x;\n}\n",
        ),
        ("class A { b; /** @type {T} */ a=x; }", "class A {\n\tb; /** @type {T} */ a = x;\n}\n"),
    ] {
        test_unambiguous(source, expected);
        test_unambiguous(expected, expected);
    }
}

#[test]
fn trailing_statement_comments() {
    test_same("export type A = number; /** @deprecated */\nexport type B = string;\n");
    test_same("export type A = number;\n/** @deprecated */\nexport type B = string;\n");
    test_same("function f() {} /* first */ /** @deprecated */\nfunction g() {}\n");
    test_same("class C {\n\ta: number; /** @deprecated */\n\tb: string;\n}\n");
    test_same("if (x) foo(); // trailing\nbar();\n");
    test_same(
        "switch (x) {\n\tcase 1:\n\t\ta();\n\t\tb(); // fall through\n\tdefault: c(); // last\n}\n",
    );
}

#[test]
fn minify_keeps_comments_in_place() {
    let mut options = crate::default_options();
    options.minify = true;
    for (source, expected) in [
        (
            "export type A = number; /** @deprecated */\nexport type B = string;",
            "export type A=number;/** @deprecated */\nexport type B=string;",
        ),
        (
            "\"use strict\" /* a */; /* b */\n(\"use strict\"); // end\nfoo();",
            "\"use strict\"/* a */;/* b */\n`use strict`;// end\nfoo();",
        ),
        (
            "((\"text\" /* inner */) /* outer */); foo();",
            "((\"text\"/* inner */)/* outer */);foo();",
        ),
        ("a /* test */ ? b /* then */ : c;", "a/* test */?b/* then */:c;"),
        ("f(a /* keep */, b);", "f(a/* keep */,b);"),
        ("f(a // keep\n, (b, c));", "f(a,// keep\n(b,c));"),
        ("a /* first */, /* second */ b, // b\nc;", "a/* first */,/* second */b,// b\nc;"),
        ("(/* left */ a + b) /* sum */ * c;", "(/* left */a+b)/* sum */*c;"),
        (r#"(/* key */ "default") === key;"#, r#"(/* key */"default")===key;"#),
        ("{ const x = 1 /* end */; }", "{const x=1/* end */;}"),
        ("for (await /* c */ using x of xs) {}", "for(await using/* c */x of xs){}"),
        (
            "outer: for (;;) { for (;;) { break /* a */ /*! b */ outer; } }",
            "outer:for(;;){for(;;){break/* a *//*! b */outer}}",
        ),
        (
            "outer: for (;;) { for (;;) { continue /* a */ /*! b */ outer; } }",
            "outer:for(;;){for(;;){continue/* a *//*! b */outer}}",
        ),
        ("const f = async /* c */ function () {};", "const f=async /* c */function(){};"),
        ("const f = function /* c */ * () {};", "const f=function/* c */*(){};"),
        ("const x = import./* c */meta;", "const x=import./* c */meta;"),
        ("function f() { return new./* c */target; }", "function f(){return new./* c */target}"),
        ("const { x: /* same */ x } = obj;", "const{x:/* same */x}=obj;"),
        ("({ x: /* same */ x } = obj);", "({x:/* same */x}=obj);"),
        ("const [a, , // hole\nb] = xs;", "const[a,,// hole\nb]=xs;"),
        ("const f = (x /* a */) /* b */ => x;", "const f=(x/* a */)/* b */=>x;"),
        ("(x,\n/* keep */\n) => x;", "x/* keep */=>x;"),
        ("function f(.../* a */ xs /* b */) {}", "function f(.../* a */xs/* b */){}"),
        (
            "@dec /* a */ @other // b\n class C { @d // c\n m(@e // p\n ...xs) {} }",
            "@dec /* a */@other// b\nclass C{@d// c\nm(@e// p\n...xs){}}",
        ),
        ("class C { static // a\n async m() {} }", "class C{\n// a\nstatic async m(){}}"),
        ("class C { async * // a\n [k]() {} }", "class C{\n// a\nasync*[k](){}}"),
        (
            "class C { static // a\n readonly [k: string]: number; }",
            "class C{\n// a\nstatic readonly [k:string]:number}",
        ),
        ("class C { [x] /* end */; }", "class C{[x]/* end */;}"),
        (r#"import { a /* x */ as b } from "m";"#, r#"import{a/* x */as b}from"m";"#),
        ("export { a as /* same */ a };", "export{a as/* same */a};"),
        (
            r#"import a from "m" with { type /* k */: /* v */ "json" };"#,
            r#"import a from"m"with{type/* k */:/* v */"json"};"#,
        ),
        ("if (x) {} /* a */ else {}", "if(x){}/* a */else{}"),
        (
            "try {} catch (e /* c */) {} /* d */ finally {}",
            "try{}catch(e/* c */){}/* d */finally{}",
        ),
        ("for (const x /* a */ of /* b */ xs) /* c */ ;", "for(const x/* a */of/* b */xs)/* c */;"),
        ("new X(/* args */);", "new X(\n/* args */\n);"),
        ("new /* a */ X /* b */ ();", "new/* a */X/* b */();"),
        ("a /* a */ . /* b */ f // c\n(x);", "a/* a */./* b */f// c\n(x);"),
        ("a?. /* gap */ [/* key */ x /* end */];", "a?./* gap */[/* key */x/* end */];"),
        (r#"require(/* path */ "m");"#, "require(\n/* path */\n\"m\");"),
        (
            r#"Reflect.defineProperty(exports, /* key */ "x", {});"#,
            "Reflect.defineProperty(exports,\n/* key */\n\"x\",{});",
        ),
        (
            r#"exports /* obj */ [/* k */ "x" /* t */] = 1;"#,
            r#"exports/* obj */[/* k */"x"/* t */]=1;"#,
        ),
        ("type T = A /* end */ | B;", "type T=A/* end */|B;"),
        ("type T = number[/* inner */];", "type T=number[/* inner */];"),
        ("const v = (x! // c\n)!;", "const v=(x!// c\n)!;"),
        (
            "interface I { a: number; // note\n b: string; }",
            "interface I{a:number;// note\nb:string;}",
        ),
        ("interface I { [Q.x /* key */]?: number; }", "interface I{[Q.x/* key */]?:number;}"),
        (
            "interface I { readonly /* index */ [k: string]: T; [Q.x] // key\n?: T; }",
            "interface I{readonly /* index */[k:string]:T;[Q.x]// key\n?:T;}",
        ),
        (
            "class C { static /* a */ readonly /* b */ [k: string]: number; }",
            "class C{static readonly /* a *//* b */[k:string]:number}",
        ),
        ("type T = [x? // label\n: string];", "type T=[x?// label\n:string];"),
        ("enum E { A, // first\n B = /* init */ 1 }", "enum E{A,// first\nB=/* init */1}"),
        ("<Box a /* key */={v} />;", "<Box a/* key */={v}/>;"),
        ("<Box {.../* spread */ props} />;", "<Box{.../* spread */props}/>;"),
        ("const f = () => (<Box /> /* keep */);", "const f=()=>(<Box/>/* keep */);"),
        ("const f = () => (1 /* keep */);", "const f=()=>(1/* keep */);"),
        (
            "const z = ((x + y /* sum */) /* inner */) * (a + b // right\n);",
            "const z=((x+y/* sum */)/* inner */)*(a+b// right\n);",
        ),
        (
            r#"("default" /* left */) === key || key === ("__esModule" /* right */);"#,
            r#"("default"/* left */)===key||key===("__esModule"/* right */);"#,
        ),
        ("const el = ok && (<></> // keep\n);", "const el=ok&&(<></>// keep\n);"),
        (r#"import X = require(/* path */ "x");"#, r#"import X=require(/* path */"x");"#),
        (r#"type T = typeof /* type */ import("m");"#, r#"type T=typeof /* type */import("m");"#),
    ] {
        test_options(source, expected, options.clone());
        test_options(expected, expected, options.clone());
    }
}

#[test]
fn comments_after_hashbang() {
    test_same("#!/usr/bin/env node\n// keep\n");
    test_same("#!/usr/bin/env node\n/* keep */\n");
    test_same("#!/usr/bin/env node\n// keep\n/* keep */\nfoo();\n");
}

#[test]
fn member_and_call_comments() {
    test_same("a /* receiver */./* name */ b /* call */(x);\n");
    test_same("a // receiver\n?.b // call\n?.(x);\n");
    test_same("a?. /* gap */[/* key */ b /* end */] /* call */();\n");
    test_same("a?. /* gap */(x);\n");
    test("a?.(x,\n // tail\n);", "a?.(\n\tx\n\t// tail\n);\n");
    test_same("new /* callee */ C /* args */(.../* spread */ args);\n");
    test_same("(/* callee */ f /* end */)((/* arg */ x));\n");
    test_same("require(\n\t/* path */\n\t\"m\"\n\t/* end */\n);\n");
    for (source, expected) in [
        ("f(a // keep\n, (b, c));", "f(\n\ta, // keep\n\t(b, c)\n);\n"),
        ("f(a /* keep */, (b, c));", "f(\n\ta /* keep */,\n\t(b, c)\n);\n"),
        ("(/* callee */ f /* call */)(x);", "(/* callee */ f /* call */)(x);\n"),
        ("new (f() /* call */)(x);", "new (f() /* call */)(x);\n"),
        ("f((x as T) /* end */);", "f(\n\tx as T /* end */\n);\n"),
        ("f((/* seq */ x, y));", "f(\n\t(/* seq */ x, y)\n);\n"),
        ("f((/* fn */ () => {}));", "f(\n\t(/* fn */ () => {})\n);\n"),
    ] {
        let options = oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() };
        test_with_parse_options(source, expected, options);
        test_with_parse_options(expected, expected, options);
    }
}

#[test]
fn expression_operand_comments() {
    test_same("const x = import./* keep */ meta;\n");
    test_same("function f() {\n\treturn new./* keep */ target;\n}\n");
    test_same("const t = tag /* tag */`value = ${x /* inner */}`;\n");
    test_same("const x = await /* value */ f();\n");
    test_same("const x = /** @type {Foo} */ ({});\n");
    test("const x = /** @type {*} */ (1);", "const x = /** @type {*} */ 1;\n");
    test_same("(x // trailing\n)++;\n");
    test_same("(/* before */ x)++;\n");
    test_same("--(obj.x /* after */);\n");
    test("++ /* before */ (x);", "++/* before */ (x);\n");
    test("(x) /* after */ --;", "(x /* after */)--;\n");
    test("((x) // after\n)++;", "(x // after\n)++;\n");
    test_same("a /* test */ ? /* yes */ b /* then */ : /* no */ c;\n");
    test_same("a // test\n? b // then\n: c;\n");
    test_same("a /* first */, /* second */ b, // b\nc;\n");
    test_same("((/* left */ a && b /* inner */) /* outer */) || /* right */ c;\n");
    test_same("a // left\n+ b // sum\n+ c;\n");
    test_same(
        "class C {\n\t#x;\n\ttest(o) {\n\t\treturn #x /* key */ in /* target */ o;\n\t}\n}\n",
    );
    for (source, expected) in [
        (
            "class C { #x; f(b) { return #x in ((b) // c\n); } }",
            "class C {\n\t#x;\n\tf(b) {\n\t\treturn #x in b; // c\n\t}\n}\n",
        ),
        ("function f(){return a + (b // c\n);}", "function f() {\n\treturn a + b; // c\n}\n"),
        ("function f(){return a && (b // c\n);}", "function f() {\n\treturn a && b; // c\n}\n"),
        (
            "function f(){return a + (b // c\n) && d;}",
            "function f() {\n\treturn a + (b // c\n\t) && d;\n}\n",
        ),
        (
            "function f(){return a + (b // c\n); // d\n}",
            "function f() {\n\treturn a + (b // c\n\t); // d\n}\n",
        ),
        ("a && /* guard */ (b || c);", "a && /* guard */ (b || c);\n"),
        ("a ? (b + c) // sum\n: d;", "a ? b + c // sum\n: d;\n"),
        ("a / /* divisor */ (b);", "a / /* divisor */ b;\n"),
        ("a, (b) /* x */, c;", "a, b /* x */, c;\n"),
        ("a && (b /* end */);", "a && (b /* end */);\n"),
        ("a ? b : (c /* end */);", "a ? b : (c /* end */);\n"),
        ("const x = ((/* first */ a), b);", "const x = ((/* first */ a), b);\n"),
        ("!(a /* end */);", "!(a /* end */);\n"),
        ("const a = [...(xs /* end */)];", "const a = [...(xs /* end */)];\n"),
        ("(x // end\n) as T;", "(x // end\n) as T;\n"),
    ] {
        test_with_parse_options(
            source,
            expected,
            oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() },
        );
        test_same(expected);
    }
}

#[test]
fn object_and_array_literal_comments() {
    test("[a, /* first */, // second\nb];", "[\n\ta,\n\t/* first */ // second\n\t,\n\tb\n];\n");
    test_same("const o = { x /* key */: x };\n");
    test_same("const o = { [k /* inside */] /* outside */: v };\n");
    test_same("const o = { .../* spread */ value };\n");
    test("const a = [value,\n // end\n];", "const a = [value // end\n];\n");
    test("const o = { value,\n /* end */ };", "const o = { value /* end */ };\n");
}

#[test]
fn destructuring_comments() {
    test_same("const { x /* keep */ } = obj;\n");
    test_same("const { x /* key */: x, y: /* value */ y } = obj;\n");
    test_same("const { [key /* in */] /* out */: value /* end */ } = obj;\n");
    test_same("const { a /* key */: b /* name */ = /* value */ 1 /* end */ } = obj;\n");
    test_same("const { /* empty */ } = obj;\n");
    test_same("const [ /* empty */ ] = xs;\n");
    test_same("const [a, , // hole\nb = /* value */ 2, .../* rest */ tail /* end */] = xs;\n");
    test_same("const [/* first */ , /* second */ , /* last */] = xs;\n");
    test_same("({x /* keep */, a /* key */: b /* name */ = /* value */ 1} = obj);\n");
    test_same("[a /* first */, , // hole\n.../* rest */ tail /* end */] = xs;\n");
}

#[test]
fn parameter_list_comments() {
    test_ts(
        "interface I<in /* a */ out /* b */ T> {}",
        "interface I</* a */ in out /* b */ T> {}\n",
    );
    test_ts("type T<A,\n// keep\n> = A;", "type T<\n\tA,\n\t// keep\n> = A;\n");
    test(
        "function f<T, // first\n/* second */>() {}",
        "function f<\n\tT,\n\t// first\n\t/* second */\n>() {}\n",
    );
    test_same("const f = async /* keep */ function() {};\n");
    test_same("const f = async function // keep\n* g() {};\n");
    test_same("type F = <T,> /* open */(x: T) /* close */ => T;\n");
    test_same("type F = new <T,> /* open */(x: T) /* close */ => T;\n");
    test_same("interface I {\n\tnew () /* a */: T;\n\t() /* b */: T;\n\tf() /* c */: T;\n}\n");
    test_same("function f /* params */(x /* a */ = /* b */ 1, .../* c */ rest /* d */) // e\n{}\n");
    test_same("function f(...xs: T[] /* type */) /* body */ {}\n");
    test_same("const f = (x /* param */) /* arrow */ => x;\n");
    test_same("const f = ({ x /* a */ }, [y /* b */]) => x;\n");
}

#[test]
fn class_comments() {
    test_same("class /* name */ C /* base */ extends /* expr */ B /* body */ {}\n");
    test_same("class C {\n\t@d /* key */ m /* params */(a /* arg */) /* body */ {}\n}\n");
    test_same(
        "class C {\n\tstatic /* open */ [/* key */ x /* end */] /* close */ = /* init */ 1;\n}\n",
    );
    test(
        "class C { static // keep\n async m() {} }",
        "class C {\n\t// keep\n\tstatic async m() {}\n}\n",
    );
    test(
        "class C { async * /* a\nb */ [k]() {} }",
        "class C {\n\t/* a\nb */\n\tasync *[k]() {}\n}\n",
    );
    test(
        "class C { x = 1; @dec static async * // before\n [k] /* after */() {} }",
        "class C {\n\tx = 1;\n\t// before\n\t@dec static async *[k] /* after */() {}\n}\n",
    );
    test_same("class C {\n\tconstructor(@d /* a */ public /* b */ readonly x: X) {}\n}\n");
}

#[test]
fn module_declaration_comments() {
    test_same("import /* a */ x /* b */, /* c */ * /* d */ as /* e */ ns /* f */ from \"m\";\n");
    test_same("import { /* a */ x /* b */ as /* c */ y /* d */ } from /* e */ \"m\" /* f */;\n");
    test_same("import { \"x\" /* name */ as /* local */ x } from \"m\";\n");
    test_same("export { type /* a */ X /* b */ as /* c */ Y /* d */ } from \"m\";\n");
    test_same("export { x /* name */ as /* alias */ x };\n");
    test_same("export * /* a */ as /* b */ ns /* c */ from \"m\";\n");
    test_same("import { /* empty */ } from \"m\" with { /* attrs */ };\n");
    test_same("export { /* empty */ };\n");
    test_same("export { /* empty */ } from \"m\";\n");
    test_same(
        "import a from \"m\" /* src */ with /* attrs */ { type /* k */: /* v */ \"json\" /* end */ };\n",
    );
    test_same("export default /* before */ x /* after */;\n");
    test_with_parse_options(
        "export default (a, b /* end */);",
        "export default (a, b /* end */);\n",
        oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() },
    );
    test_same("export = /* before */ x /* after */;\n");
    test_same("export as namespace Foo /* end */;\n");
}

#[test]
fn control_flow_comments() {
    test("for (await /* c */ using x of xs) {}", "for (await using /* c */ x of xs) {}\n");
    test_same("try {} catch /* param */ (err) {}\n");
    test_same("switch (x) {\n\tdefault /* last */: break;\n}\n");
    test_same("if (x) {} /* a */ else if (y) {} /* b */ else {}\n");
    test("if (x) {} else /* a */ if /* b */ (y) {}", "if (x) {} else /* a */ /* b */ if (y) {}\n");
    test(
        "function f() { if (x) {} else if // keep\n(y) {} }",
        "function f() {\n\tif (x) {} else\n\t// keep\n\tif (y) {}\n}\n",
    );
    test_same("try {} /* a */ catch (/* b */ e /* c */) /* d */ {} /* e */ finally {}\n");
    test_same("try {} // a\ncatch (e // b\n) {} // c\nfinally {}\n");
    test_same("do {} /* a */ while (/* b */ x /* c */);\n");
    test_same("for (/* a */ i = 0 /* b */; /* c */ i < 3 /* d */; /* e */ i++ /* f */) {}\n");
    test_same("for (/* a */ key /* b */ in /* c */ obj /* d */);\n");
    test_same("for (const x /* a */ of /* b */ xs /* c */) /* d */ ;\n");
    test_same("label /* a */: while (x) {\n\tbreak /* b */ label /* c */;\n}\n");
    test_same("outer: for (;;) {\n\tfor (;;) {\n\t\tbreak /* a */ /*! b */ outer;\n\t}\n}\n");
    test_same("outer: for (;;) {\n\tfor (;;) {\n\t\tcontinue /* a */ /*! b */ outer;\n\t}\n}\n");
    test_same("switch (x /* a */) {\n\tcase /* b */ y /* c */: break;\n}\n");
    test_same("switch (x) {\n\t/* inside */\n}\n");
}

#[test]
fn restricted_operand_comments() {
    test(
        "function* f() { yield /* a */ * // b\ny; }",
        "function* f() {\n\tyield* (\n\t/* a */ // b\n\ty);\n}\n",
    );
    test_same("function f() {\n\treturn value /* keep */;\n}\n");
    test_same("function f() {\n\tthrow value // keep\n\t;\n}\n");
    test_same("function* f() {\n\tyield* items /* keep */;\n}\n");
    test(
        "function* f(){yield* /* before */ (x, y);}",
        "function* f() {\n\tyield* (/* before */ x, y);\n}\n",
    );
    let options = oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() };
    test_with_parse_options(
        "function* f(){yield* // keep\n(items);}",
        "function* f() {\n\tyield* (\n\t// keep\n\titems);\n}\n",
        options,
    );
    let expected = "function* f() {\n\tyield* (\n\t// before\n\tx /* inner */);\n}\n";
    test_with_parse_options("function* f(){yield* // before\n(x /* inner */);}", expected, options);
    test_with_parse_options(expected, expected, options);
    for (source, expected) in [
        (
            "throw (// #__PURE__\n/* inner */ foo());",
            "throw (\n/* inner */ // #__PURE__\nfoo());\n",
        ),
        (
            "throw (// #__PURE__\n/* inner */ new Foo());",
            "throw (\n/* inner */ // #__PURE__\nnew Foo());\n",
        ),
    ] {
        test_with_parse_options(source, expected, options);
        test_with_parse_options(expected, expected, options);
    }
}

#[test]
fn trailing_comments_after_removing_else_or_finally() {
    use oxc_allocator::Allocator;
    use oxc_ast::ast::Statement;
    use oxc_codegen::Codegen;
    use oxc_parser::Source;
    use oxc_span::SourceType;

    let allocator = Allocator::default();
    let source = "if (x) {} /* if */ else {}\ntry {} catch {} /* keep */ finally {} /* end */";
    let mut program = Source::from_str(source, SourceType::mjs(), &allocator).parse().program;
    let Statement::IfStatement(stmt) = &mut program.body[0] else { unreachable!() };
    stmt.alternate = None;
    let Statement::TryStatement(stmt) = &mut program.body[1] else { unreachable!() };
    stmt.finalizer = None;

    for (minify, expected) in [
        (false, "if (x) {} /* if */\ntry {} catch {} /* keep */\n/* end */\n"),
        (true, "if(x){}/* if */\ntry{}catch{}/* keep */\n/* end */\n"),
    ] {
        let mut options = crate::default_options();
        options.minify = minify;
        let code = Codegen::new().with_options(options.clone()).build(&program).code;
        assert_eq!(code, expected);
        test_options(&code, expected, options);
    }
}

#[test]
fn typescript_type_annotation_comments() {
    test_with_parse_options(
        "function f(x: /* keep */ (A | B)) {}",
        "function f(x: /* keep */ A | B) {}\n",
        oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() },
    );
    test_same("const n /* count */: number /* units */ = 1;\n");
    test_same("type Guard = (x /* input */: unknown) /* check */ => x is /* narrowed */ string;\n");
    test_same("type Ctor = new () /* result */ => C;\n");
    test_same("type Ctor = abstract /* keep */ new () => object;\n");
    test_same("type Ctor = abstract // keep\nnew () => object;\n");
    test_same("function f(x\n// input\n: number) /* result */: void {}\n");
    test_same("interface I {\n\t[key /* key */: string] /* value */: number /* units */;\n}\n");
}

#[test]
fn typescript_inline_type_comments() {
    test("type T = [A,\n// keep\n];", "type T = [\n\tA,\n\t// keep\n];\n");
    test_same("type T = (x: unknown) => asserts /* name */ x is X;\n");
    test_same("type T<V,> = V extends infer U /* name */ extends X ? U : never;\n");
    let options = oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() };
    test_with_parse_options(
        "type T = X extends /* before */ (infer Y extends Z) /* after */ ? Y : never;",
        "type T = X extends /* before */ infer Y extends Z /* after */ ? Y : never;\n",
        options,
    );
    for (source, expected) in [
        (
            "declare function f(x:T):x is (/* a */ (U) /* b */);",
            "declare function f(x: T): x is /* a */ U /* b */;\n",
        ),
        (
            "function f(x:T):asserts x is (/* a */ (U) /* b */){}",
            "function f(x: T): asserts x is /* a */ U /* b */ {}\n",
        ),
        ("const f=(x:T):((U // a\n))=>true;", "const f = (x: T): ((U // a\n)) => true;\n"),
        (
            "const f=(x:T):x is (T | ((U // a\n)) // b\n)=>true;",
            "const f = (x: T): x is ((T | U // a\n// b\n)) => true;\n",
        ),
        (
            "const f=(x:T):asserts x is ((U /* a\n */))=>{};",
            "const f = (x: T): asserts x is ((U /* a\n */)) => {};\n",
        ),
        (
            "const f=(x:T):/* c */((// a\nU/* b */))=>true;",
            "const f = (x: T): ((\n/* c */ // a\nU /* b */)) => true;\n",
        ),
        ("type Z=[((U) // a\n)?];", "type Z = [(U // a\n)?];\n"),
        ("type Z=((T) // a\n)[U];", "type Z = (T // a\n)[U];\n"),
        ("type Z=F<((T) // a\n)[]>;", "type Z = F<(T // a\n)[]>;\n"),
        ("type T = keyof /* keys */ (A | B);\n", "type T = keyof (/* keys */ A | B);\n"),
        ("type T = A & /* rest */ (B | C);\n", "type T = A & (/* rest */ B | C);\n"),
    ] {
        test_with_parse_options(source, expected, options);
        test_with_parse_options(expected, expected, options);
    }
    let source = "type T = (X // keep\n) extends Y ? A : B;\n";
    test_with_parse_options(source, source, options);
    test_same(
        "interface I</* p */ T,> {\n\t/* member */ f(x: Box</* arg */ T /* end */>): T /* result */;\n}\n",
    );
    test_same("class C implements /* a */ A {}\n");
    test("class C extends B<T> /* end */\n{}", "class C extends B<T> /* end */ {}\n");
    test_idempotency("class C extends B<T> /* end */\n{}");
    test_idempotency("class C implements I /* end */\n{}");
    test_idempotency("interface I extends Base /* end */\n{}");
    test_same("foo\n// type argument\n<T>(a);\n");
}

#[test]
fn typescript_declaration_comments() {
    test_same("export declare /* keep */ function f(/* params */): void;\n");
    test_same("export declare /* keep */ class C {}\n");
    test_same("export abstract /* keep */ class A {}\n");
    test(
        "export declare /* first */ abstract /* second */ class B {}",
        "export declare abstract /* first */ /* second */ class B {}\n",
    );
    test_same("export declare /* keep */ namespace N {\n\ttype T = string;\n}\n");
    test_same("export declare /* keep */ enum E {\n\tX\n}\n");
    test_same("export const /* keep */ enum F {\n\tX\n}\n");
    test(
        "export declare /* first */ const /* second */ enum G { X }",
        "export declare const /* first */ /* second */ enum G {\n\tX\n}\n",
    );
    test_same("export declare /* keep */ interface I {}\n");
    test_same("export declare /* keep */ type T = string;\n");
    test_same("export declare /* keep */ module \"m\" {}\n");
    test_same("export declare /* keep */ global {}\n");
    test_same("import /* before */ A /* after */ = B.C;\n");
    test_same("enum F {\n\tA /* live */ = 1\n}\n");
    test(
        r#"enum E { A /* a */ = 1, "B" /* b */ = 2, [/* c */ "C" /* d */] = 3, [/* e */ `D` /* f */] = 4 }"#,
        "enum E {\n\tA /* a */ = 1,\n\t\"B\" /* b */ = 2,\n\t[/* c */ \"C\" /* d */] = 3,\n\t[/* e */ `D` /* f */] = 4\n}\n",
    );
    test_same("enum E {\n\tA, // first\n\tB = /* value */ 2\n}\n");
    test_same("enum E {\n\tA,\n\t// keep\n}\n");
    test(
        "enum E { A // first\n/* second */, B }",
        "enum E {\n\tA, // first\n\t/* second */\n\tB\n}\n",
    );
    test_same("enum E {\n\tA // key\n\t= 1\n}\n");
    test_same(
        "interface I {\n\treadonly /* key */ x /* optional */?: number; // first\n\tf /* call */(): void;\n}\n",
    );
    test_same("interface I {\n\t/* empty */\n}\n");
    test_same("namespace N {\n\t/* empty */\n}\n");
    test_same("type T = {\n\t[/* key */ key: string /* end */]: number;\n};\n");
    test_same("type T = {\n\treadonly /* index */ [k: string]: number;\n};\n");
    test(
        "class C { static // keep\n readonly [k: string]: number; }",
        "class C {\n\t// keep\n\tstatic readonly [k: string]: number;\n}\n",
    );
    test(
        "class C { static /* a\nb */ readonly [k: string]: number; }",
        "class C {\n\t/* a\nb */\n\tstatic readonly [k: string]: number;\n}\n",
    );
    test(
        "class C { static /* a */ readonly /* b */ [k: string]: number; }",
        "class C {\n\tstatic readonly /* a */ /* b */ [k: string]: number;\n}\n",
    );
    test_same("interface I {\n\treadonly /* before */ [Q.x /* inner */] /* after */?: T;\n}\n");
    test_same("interface I {\n\t[Q.x] // key\n\t?(): T;\n\tfoo? /* end */;\n}\n");
    test_same("interface I {\n\tget /* before */ [Q.x](): T;\n}\n");
    test_same("declare module \"m\" with {\n\t/* b */\n} {}\n");
}

#[test]
fn typescript_module_attribute_comments() {
    test_same("declare module \"m\" with /* attrs */ {} /* end */;\n");
    test_same("declare module \"m\" // name\nwith // attrs\n{\n\ttype: \"css\";\n} // end\n{}\n");
    test_same("declare module \"m\" with\n// attrs\n{};\n");
    test_same("declare module \"m\" with {\n\ttype /* key */: /* value */ \"css\";\n};\n");
    test_same("declare module \"m\" with {\n\t\"type\" // key\n\t: // value\n\t\"css\";\n};\n");
    test(
        r#"declare module "m" with { type: "css" /* entry */; /* inside */ } {}"#,
        "declare module \"m\" with {\n\ttype: \"css\" /* entry */;\n\t/* inside */\n} {}\n",
    );
}

#[test]
fn typescript_type_and_declaration_name_comments() {
    test_same("type /* name */ T /* eq */ = [/* tuple */];\n");
    test_same("type T = [x /* label */? /* colon */: string];\n");
    test_same("type T = [x? // label\n: string];\n");
    test_same("type A = T[/* array */];\n");
    test_same(
        "type M = { readonly /* bracket */ [/* key */ K in X] /* colon */: V; /* end */ };\n",
    );
    test_same("type M = { [K in X]: V;\n// end\n};\n");
    test_same("type T = A./* name */ B;\n");
    test_same("namespace /* id */ A./* nested */ B /* dot */.C {}\n");
    test_same("interface /* id */ I /* name */ extends A {}\n");
    test_same("enum /* id */ E {}\n");
    test_same(
        "type T = import(\"pkg\", /* options */ { with: { type: \"json\" } } /* end */).Item;\n",
    );
}

#[test]
fn typescript_expression_comments() {
    test_same("function f() {\n\treturn (\n\t// inner\n\tx as T).x;\n}\n");
    test_same("function* f() {\n\tyield (\n\t// inner\n\tx as any) + 1;\n}\n");
    test_same("const v = (/* a */ x satisfies T /* b */).x;\n");
    test_same("const v = (/* a */ f<T> /* b */).x;\n");
    test_same("const v = x! /* c */.y;\n");
    test_same("const a = (x! // note\n)!;\n");
    test_same("(x! // note\n)++;\n");
    test_ts("(/* a */ <T>v /* b */).y;", "(/* a */ <T>v /* b */).y;\n");
    test_with_parse_options(
        "const a = (x! // note\n) as T;",
        "const a = (x! // note\n) as T;\n",
        oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() },
    );
}

#[test]
fn assignment_and_expression_comments() {
    let options = oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() };
    for source in [
        "(/* target */ x) = y;\n",
        "(/* target */ obj.x /* inner */) += y;\n",
        "(/* target */ x as number) = y;\n",
        "const f = () => (value // body\n);\n",
    ] {
        test_same(source);
        test_with_parse_options(source, source, options);
    }
    for (source, expected) in [
        (
            "x /* left */ += /* right */ (y /* inner */) /* end */;\n",
            "x /* left */ += (/* right */ y /* inner */) /* end */;\n",
        ),
        ("(/* before */ {x} = obj) /* after */;\n", "(/* before */ {x} = obj /* after */);\n"),
        (
            "const x = /* before */ (value /* inner */) /* after */;\n",
            "const x = (/* before */ value /* inner */) /* after */;\n",
        ),
    ] {
        test_same(source);
        test_with_parse_options(source, expected, options);
        test_with_parse_options(expected, expected, options);
    }
    for (source, expected) in [
        ("(/* keep */ (obj[i])) = [x];", "(/* keep */ obj[i]) = [x];\n"),
        ("((x) /* inner */) /* outer */ = y;", "x /* inner */ /* outer */ = y;\n"),
        ("(x) /* keep */ = y;", "x /* keep */ = y;\n"),
        ("((x)) /* first */ /* second */ = y;", "x /* first */ /* second */ = y;\n"),
        ("(x) // left\n= y;", "x // left\n= y;\n"),
    ] {
        test(source, expected);
        test_with_parse_options(source, expected, options);
    }
    let source = "(x) /* a */ += /* b */ (y /* c */);";
    test(source, "x /* a */ += /* b */ (y /* c */);\n");
    test_with_parse_options(source, "x /* a */ += (/* b */ y /* c */);\n", options);
    test_same("x // left\n= y // right\n;\n");
}

#[test]
fn operand_comments_with_stripped_parentheses() {
    let options = oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() };
    for (source, expected) in [
        (
            "[a,(/* before */b,c/* after */),d];",
            "[\n\ta,\n\t(/* before */ b, c /* after */),\n\td\n];\n",
        ),
        ("<A>{(/* before */a,b/* after */)}</A>;", "<A>{(/* before */ a, b /* after */)}</A>;\n"),
        (
            "const s = `${/* before */ (x) /* after */}`;",
            "const s = `${/* before */ x /* after */}`;\n",
        ),
        ("(a,b/* callee */)();", "(a, b /* callee */)();\n"),
        ("(a?b:c/* callee */)();", "(a ? b : c /* callee */)();\n"),
        ("f(a?b:c/* first */,d);", "f(\n\ta ? b : c /* first */,\n\td\n);\n"),
        ("a = (b + c /* inner */) /* outer */ * d;", "a = (b + c /* inner */ /* outer */) * d;\n"),
        ("(x=y/* inner */)/* outer */+z;", "(x = y /* inner */ /* outer */) + z;\n"),
        (
            "type T = (A & B) /* a */ | (// b\nC | D);",
            "type T = A & B /* a */ | (\n// b\nC | D);\n",
        ),
        ("({x}=y/* inner */)/* outer */;", "({x} = y /* inner */ /* outer */);\n"),
        (
            "const z = ((x + y /* sum */) /* inner */) * (a + b // right\n);",
            "const z = (x + y /* sum */ /* inner */) * (a + b // right\n);\n",
        ),
    ] {
        test_with_parse_options(source, expected, options);
        test_with_parse_options(expected, expected, options);
    }
    for source in ["for ((a in b /* left */) + c;;) {}\n", "for (a && (b in c /* right */);;) {}\n"]
    {
        test_same(source);
        test_with_parse_options(source, source, options);
    }
    for source in [
        "const x = (/* keep */ a + b) * c;\n",
        "const x = (/* keep */ a && b) ?? c;\n",
        "const x = (/* before */ a /* after */) + b;\n",
        "const x = (/* keep */ a ? b : c) ? x : y;\n",
        "const x = (/* keep */ value) as T;\n",
        "const x = (/* keep */ value) satisfies T;\n",
        "const x = (/* keep */ value)!;\n",
        "const x = (/* keep */ f)<T>;\n",
        "const x = (/* keep */ (x: T) => x) satisfies F;\n",
        "function f() {\n\treturn (\n\t// keep\n\ta) + b;\n}\n",
    ] {
        test_with_parse_options(source, source, options);
    }
    test_with_parse_options(
        "const x = (a) /* keep */ as T;",
        "const x = a /* keep */ as T;\n",
        options,
    );
    test_with_parse_options("const x = ((a) // keep\n)!;", "const x = (a // keep\n)!;\n", options);
    test_with_parse_options(
        "const x = ((f) /* keep */)<T>;",
        "const x = f /* keep */<T>;\n",
        options,
    );
}

#[test]
fn parenthesized_expression_trailing_comments() {
    test_same("const f = () => (1 /* keep */);\n");
    test_same("const f = () => ((1 /* inner */) /* outer */);\n");
    test_same("const x = (a /* left */) + (b /* right */);\n");
    test_same("const z = ((x + y /* sum */) /* inner */) * (a + b // right\n);\n");
    test_same("const x = (value /* before */) as T;\n");
    test_same("const x = (value as T /* after */).prop;\n");
    test_same("const x = (a || b /* left */) && (c || d /* right */);\n");
}

#[test]
fn jsx_expression_trailing_comments() {
    test_same("const f = () => (<Box /> /* keep */);\n");
    test_same("const f = () => (<>text</> /* keep */);\n");
    test_same("const el = <>{ok && (<Box /> // keep\n)}</>;\n");
    test_same("const el = ok ? (<A /> /* a */) : (<B /> /* b */);\n");
    test_same("function f() {\n\treturn (<Box /> // keep\n\t);\n}\n");
    test_same("const f = () => ((<Box /> /* inner */) /* outer */);\n");
    test_same("f((<Box /> /* inner */));\n");
    test("f(<Box />, // argument\n);", "f(\n\t<Box />\n\t// argument\n);\n");
    test_idempotency("f(<Box />, // argument\n);");
    test_with_parse_options(
        "const f = () => (<>text</> /* keep */);",
        "const f = () => (<>text</> /* keep */);\n",
        oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() },
    );
    test_with_parse_options(
        "const el = (<Box /> // keep\n) as T;",
        "const el = (<Box /> // keep\n) as T;\n",
        oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() },
    );
}

#[test]
fn jsx_opening_element_trailing_comments() {
    test("<Foo\n  // name\n>x</Foo>;", "<Foo // name\n>x</Foo>;\n");
    test("<div\n  // name\n/>;", "<div // name\n/>;\n");
    test_same("<div-- /* name */ />;\n");
    test_same("<Foo.Bar /* name */>x</Foo.Bar>;\n");
    test_same("<Foo a // attr\n>x</Foo>;\n");
    test_same("<Foo id={x} /* attr */ />;\n");
    test_same("<Foo {...props} // spread\n/>;\n");
    test_same("<Foo // name\na // attr\nb />;\n");
}

#[test]
fn jsx_tag_comments() {
    test_same("< /* open */ >text</ /* close */ >;\n");
    test_same("<\n// first\n/* second */\n><div></div></>;\n");
    test_same("< /* name */ div></div>;\n");
    test_same("<Foo /* object */. /* property */ Bar></ /* close */ Foo.Bar /* end */>;\n");
    test_same("<svg /* ns */: /* name */ path / /* end */ >;\n");
    test_same("<Foo>< /* close */ /Foo>;\n");
}

#[test]
fn jsx_attribute_and_expression_comments() {
    test_same("<Foo a /* key */= /* value */ {x /* end */} />;\n");
    test_same("<Foo ns:attr /* key */= /* value */ \"text\" />;\n");
    test_same("<Foo child= /* value */ <Bar /> />;\n");
    test_same("<Foo>{x // end\n}</Foo>;\n");
    test_same(
        "<Foo {.../* before */ props /* after */}>{ /* spread */ ...items // end\n}</Foo>;\n",
    );
}

#[test]
fn only_drop_comments_on_removed_nodes() {
    use oxc_allocator::Allocator;
    use oxc_codegen::{Codegen, CodegenOptions};
    use oxc_parser::{ParseOptions, Source};
    use oxc_semantic::SemanticBuilder;
    use oxc_span::SourceType;

    let allocator = Allocator::default();
    for (source_type, survivor) in [
        (SourceType::ts(), "enum F { A /* live */ = 1 }"),
        (SourceType::ts(), "interface I { /* live */ }"),
        (SourceType::ts(), "type Box</* live */ T> = T;"),
        (SourceType::ts(), "import Alias = /* live */ A.B;"),
        (SourceType::ts(), "import M = require(/* live */ 'm');"),
        (SourceType::ts(), "type T = typeof /* live */ import('m');"),
        (SourceType::ts(), "function f(x: /* live */ (A | B)) {}"),
        (SourceType::jsx(), "const el = <Box /* live */ />;"),
        (SourceType::jsx(), "const el = <Box>{() => (1 /* live */)}</Box>;"),
        (SourceType::tsx(), "const el = < /* live */ ></>;"),
        (SourceType::mjs(), "import { a /* live */ as b } from 'mod';"),
        (SourceType::mjs(), "if (x) {} /* live */\nelse {}"),
        (SourceType::mjs(), "const x = a + (b /* live */ * c);"),
        (SourceType::mjs(), "const { x /* live */ } = obj;"),
    ] {
        let source = format!("// gone\nconst dead = /* #__PURE__ */ f(); {survivor}");
        for (minify, preserve_parens) in
            [(false, true), (true, true), (false, false), (true, false)]
        {
            let ret = Source::from_str(&source, source_type, &allocator)
                .parse_with_options(ParseOptions { preserve_parens, ..ParseOptions::default() });
            assert!(ret.diagnostics.is_empty(), "Invalid source: {source}");
            let mut program = ret.program;
            program.body.remove(0);
            let codegen = || {
                Codegen::new().with_options(CodegenOptions { minify, ..CodegenOptions::default() })
            };
            let code = codegen().build(&program).code;
            assert!(!code.contains("gone"));
            assert!(!code.contains("PURE"));
            assert_eq!(code.matches("/* live */").count(), 1, "{survivor}");
            SemanticBuilder::new().with_build_nodes(true).build(&program);
            assert_eq!(codegen().build(&program).code, code);
        }
    }
}

// A leading comment inside a `pife` arrow alternate of a `?:` must stay
// inside the paren wrap on every codegen pass; otherwise the parser re-
// anchors the shifted comment and the next pass drops it.
#[test]
fn test_comment_inside_pife_arrow_alternate_of_conditional() {
    test(
        "export const x = foo ? bar : (\n  // explanatory comment\n  (a, b) => a + b\n);",
        "export const x = foo ? bar : (\n// explanatory comment\n(a, b) => a + b);\n",
    );
    test_idempotency(
        "export const x = foo ? bar : (\n  // explanatory comment\n  (a, b) => a + b\n);",
    );
}

#[test]
fn test_comment_inside_pife_function_alternate_of_conditional() {
    test_idempotency(
        "export const x = foo ? bar : (\n  // explanatory comment\n  function(c) { return c }\n);",
    );
}

// A line comment between a conditional `:` and a plain (non-pife) alternate must
// be preserved. It was previously treated as a trailing comment of `:` and
// dropped, which broke codegen idempotency once a transform emits
// `? consequent : // comment\nalternate` (e.g. lowered optional chaining).
#[test]
fn test_line_comment_after_conditional_colon() {
    test("x = cond ? a : // c\nb;", "x = cond ? a : \n// c\nb;\n");
    test_idempotency("x = cond ? a : // c\nb;");
    // Real-world shape: `a?.b() ?? c` with a leading comment, after lowering.
    test_idempotency("x = (_a = a) === null || _a === void 0 ? void 0 : // c1\n// c2\n_a.b();");
}

#[test]
fn test_comments_not_stranded_at_line_end() {
    // A break before a legal comment.
    test("x = a ? b : /* c */ /*! L */ d;", "x = a ? b : \n/* c */\n/*! L */ d;\n");
    test_idempotency("x = a ? b : /* c */ /*! L */ d;");
    // Indented, as the next pass sees the legal comment at a line start.
    test("x = { a: /* c */ /*! L */ b, c };", "x = {\n\ta:\n\t/* c */\n\t/*! L */ b,\n\tc\n};\n");
    test_idempotency("x = { a: /* c */ /*! L */ b, c };");
    // A line comment, which ends its line.
    test("x = `a${( // c\nb)}c`;", "x = `a${\n// c\nb}c`;\n");
    test_idempotency("x = `a${( // c\nb)}c`;");
}

// The groups on nested parentheses print back to back, so they are laid out as one group.
// Caught on webpack's `BasicEvaluatedExpression.js`.
#[test]
fn test_comments_on_nested_parenthesized_operand() {
    use oxc_codegen::{CodegenOptions, CommentOptions};

    let source =
        "x = a ? undefined : /** @type {A} */ (\n\t/** @type {B} */ (expression).range\n);";
    test(source, "x = a ? undefined : \n/** @type {A} */\n/** @type {B} */ expression.range;\n");
    test_idempotency(source);
    test_idempotency(
        "x = a ? /* istanbul ignore next */ (\n\t/* istanbul ignore next */ (expression).range\n) : b;",
    );
    test_idempotency("a ? /* istanbul ignore next */ (\n  /* istanbul ignore next */\n  b\n) : c;");
    test_idempotency("a ? /* istanbul ignore next */ (\n  // istanbul ignore next\n  b\n) : c;");
    test_idempotency("x = a ? undefined : /*! A */ (\n  /** @type {B} */\n  /*! C */\n  expr\n);");
    test_idempotency("x = a ? b : /* c1 */ (\n  /* c2 */ (\n    /*! L */\n    d\n  )\n);");
    test_idempotency("x = a ? b : /* c1 */ (\n  /* c2 */ (\n    // c3\n    d\n  )\n);");
    // A comment that ended its line still ends it when the next group started on the same line.
    test("x = a ? b : // c1\n(/* c2 */ d);", "x = a ? b : \n// c1\n/* c2 */ d;\n");
    test("x = a ? b :\n/* c1 */\n(/* c2 */ d);", "x = a ? b : \n/* c1 */\n/* c2 */ d;\n");
    // Indented like a comment that started a line.
    test_idempotency("x = { a:\n/* c1 */\n(/*! L */ b), c };");
    // Minified, with comments kept.
    let options =
        CodegenOptions { comments: CommentOptions::default(), ..CodegenOptions::minify() };
    test_idempotency_options("x = a ? b : /* c1 */ (\n  /* c2 */ /*! L */\n  d\n);", &options);
}

#[test]
fn test_comments_before_expression_operands() {
    // https://github.com/oxc-project/oxc/issues/21301
    // https://github.com/oxc-project/oxc/issues/24324
    test(
        "const value = a ?? /* istanbul ignore next */ [];",
        "const value = a ?? /* istanbul ignore next */ [];\n",
    );
    test(
        "const value = a && /* istanbul ignore next */ otherValue;",
        "const value = a && /* istanbul ignore next */ otherValue;\n",
    );
    test(
        "const value = a ? /* istanbul ignore next */ first : second;",
        "const value = a ? /* istanbul ignore next */ first : second;\n",
    );
    test(
        "condition ?\n  /* v8 ignore next */ uncovered() :\n  coveredAlternate();",
        "condition ?\n/* v8 ignore next */ uncovered() : coveredAlternate();\n",
    );
    test(
        "const value = { aFunction: /* istanbul ignore next */ () => {} };",
        "const value = { aFunction: /* istanbul ignore next */ () => {} };\n",
    );
    test(
        "const props = { removeSelection:\n  /* v8 ignore next */ () => onUpdate(null) };",
        "const props = { removeSelection:\n/* v8 ignore next */ () => onUpdate(null) };\n",
    );
}

#[test]
fn test_comments_before_expression_operands_idempotency() {
    test_idempotency("const value = a ?? /* istanbul ignore next */ [];");
    test_idempotency("const value = a && /* istanbul ignore next */ otherValue;");
    test_idempotency("const value = a ? /* istanbul ignore next */ first : second;");
    test_idempotency("condition ?\n  /* v8 ignore next */ uncovered() :\n  coveredAlternate();");
    test_idempotency("const value = { aFunction: /* istanbul ignore next */ () => {} };");
}

#[test]
fn test_property_key_annotations_before_literals() {
    use oxc_codegen::{CodegenOptions, CommentOptions};

    let annotation_only = CodegenOptions {
        comments: CommentOptions { normal: false, ..CommentOptions::default() },
        ..CodegenOptions::default()
    };
    let source = r#"const key = /* @__KEY__ */ "_field";
const lineKey = // #__KEY__
"_field";
object[/* #__KEY__ */ `_field`];"#;
    crate::tester::test_options(
        source,
        r#"const key = /* @__KEY__ */ "_field";
const lineKey = // #__KEY__
"_field";
object[/* #__KEY__ */ `_field`];
"#,
        annotation_only.clone(),
    );
    crate::tester::test_options(
        "use(/* @__KEY__ */ \"_field\");",
        "use(\n\t/* @__KEY__ */\n\t\"_field\"\n);\n",
        annotation_only.clone(),
    );

    let minify_with_annotations = CodegenOptions { minify: true, ..annotation_only.clone() };
    crate::tester::test_options(
        "(/* @__KEY__ */ \"_field\");",
        "/* @__KEY__ */`_field`;",
        minify_with_annotations.clone(),
    );

    test_idempotency_options(source, &annotation_only);
    test_idempotency_options("(/* @__KEY__ */ \"_field\");", &minify_with_annotations);

    crate::tester::test_options(
        "const key = /* @__KEY__ */ \"_field\";",
        "const key = \"_field\";\n",
        CodegenOptions {
            comments: CommentOptions { annotation: false, ..CommentOptions::default() },
            ..CodegenOptions::default()
        },
    );
}

// A mid-line comment group must not receive a full indent: `print_comments`
// used to inject `indent` tabs before any group whose first comment was not
// preceded by a newline, so indented emission sites (`key: /** c */ value`)
// grew indentation on every codegen pass (monitor-oxc caught this on
// webpack's `source: /** @type {string} */ (source)` shorthand collapse).
#[test]
fn test_object_property_value_comments() {
    test("const o = { x: (x /* trailing */) };", "const o = { x /* trailing */ };\n");
    test(
        "const o = { x: ((x /* inner */) /* outer */) };",
        "const o = { x /* inner */ /* outer */ };\n",
    );
    test_with_parse_options(
        "const o = { prop: (/* v8 ignore start */ value() /* v8 ignore stop */) };",
        "const o = { prop: /* v8 ignore start */ value() /* v8 ignore stop */ };\n",
        oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() },
    );
    test(
        "function f(source) {\n\treturn {\n\t\tsource: /** @type {string} */ (source),\n\t\tother: 1\n\t};\n}",
        "function f(source) {\n\treturn {\n\t\t/** @type {string} */ source,\n\t\tother: 1\n\t};\n}\n",
    );
    test_idempotency(
        "function f(source) {\n\treturn {\n\t\tsource: /** @type {string} */ (source),\n\t\tother: 1\n\t};\n}",
    );
}

// A comment group ending in a newline before a mid-expression operand must
// re-indent the operand: pass 1 otherwise leaves it at column 0 while the
// reparse anchors the group to the item and indents it (monitor-oxc dce
// caught this on storybook's `argument: /** @type {Expression} */ (argument)`
// with the group on its own lines).
#[test]
fn test_newline_comment_group_before_object_property_value() {
    test(
        "function f(argument) {\n\treturn {\n\t\ttype: 1,\n\t\targument:\n\t\t// c1\n\t\t/** @type {Expression} */\n\t\t(argument)\n\t};\n}",
        "function f(argument) {\n\treturn {\n\t\ttype: 1,\n\t\t// c1\n\t\t/** @type {Expression} */\n\t\targument\n\t};\n}\n",
    );
    test_idempotency(
        "function f(argument) {\n\treturn {\n\t\ttype: 1,\n\t\targument:\n\t\t// c1\n\t\t/** @type {Expression} */\n\t\t(argument)\n\t};\n}",
    );
}

// An annotation before a parenthesized logical RHS anchors to the `(`, which
// `Binaryish::right()` strips — the lookup must check the unstripped span too.
// This is the reparse shape of a lowered optional chain (monitor-oxc
// transformer caught it on `a?.x || /* istanbul ignore next */ a?.y`).
#[test]
fn test_annotation_before_parenthesized_logical_rhs() {
    test(
        "x = a || /* istanbul ignore next */ (b ? c : d);",
        "x = a || /* istanbul ignore next */ (b ? c : d);\n",
    );
    test_idempotency("x = a || /* istanbul ignore next */ (b ? c : d);");
    // The comment can also anchor INSIDE the parens — the helpers probe
    // every parenthesized layer, at all emission sites. It hoists before the
    // `(`, where the reparse re-anchors it, so the rendering is stable.
    test(
        "x = a || (/* istanbul ignore next */ b ? c : d);",
        "x = a || /* istanbul ignore next */ (b ? c : d);\n",
    );
    test_idempotency("x = a || (/* istanbul ignore next */ b ? c : d);");
    test("y = { k: (/* lingui */ v) };", "y = { k: /* lingui */ v };\n");
    test_idempotency("y = { k: (/* lingui */ v) };");
}

// In minify mode (comments kept, whitespace removed) a comment group glues to
// the next token with no space: `print_indent` never consumes the pending
// indent-as-space under minify, so an emitting consumer would make spacing
// depend on which printer consumed the group (`*/ x` vs `*/x`) — monitor-oxc
// whitespace caught this on webpack's `/** @type {string} */ (source)`.
#[test]
fn test_minify_comment_glue_idempotency() {
    use oxc_codegen::CodegenOptions;
    let minify_with_comments = CodegenOptions { minify: true, ..CodegenOptions::default() };
    crate::tester::test_options(
        "const x = { source: /** @type {string} */ (source), other: 1 };",
        "const x={/** @type {string} */source,other:1};",
        minify_with_comments.clone(),
    );
    test_idempotency_options(
        "const x = { source: /** @type {string} */ (source), other: 1 };",
        &minify_with_comments,
    );

    let source = "const x = /** @type {A} */\n/** @type {unknown} */{}; x.y = /** @type {B} */\n/** @type {unknown} */b;";
    let expected = "const x=(\n/** @type {A} */\n/** @type {unknown} */{});x.y=\n/** @type {B} */\n/** @type {unknown} */b;";
    for input in [source, expected] {
        crate::tester::test_options_with_source_type(
            input,
            expected,
            oxc_span::SourceType::unambiguous(),
            minify_with_comments.clone(),
        );
    }
}

#[test]
fn test_normal_comment_before_logical_rhs() {
    test_same("const value = a ?? /* plain comment */ [];\n");
    test(
        "const value = a || //\n////////\n(b, c);",
        "const value = a || \n//\n////////\n(b, c);\n",
    );
}

#[test]
fn test_comment_before_template_literal_interpolation() {
    // https://github.com/oxc-project/oxc/issues/22049
    test(
        "const value = `color: ${/* v8 ignore next -- @preserve */ ({ theme }) => theme.color}`;",
        "const value = `color: ${/* v8 ignore next -- @preserve */ ({ theme }) => theme.color}`;\n",
    );
    test(
        "const value = `color: ${\n  /* v8 ignore next -- @preserve */\n  ({ theme }) => theme.color\n};`;",
        "const value = `color: ${\n/* v8 ignore next -- @preserve */\n({ theme }) => theme.color};`;\n",
    );
    test_idempotency(
        "const value = `color: ${/* v8 ignore next -- @preserve */ ({ theme }) => theme.color}`;",
    );
    test_idempotency(
        "const value = `color: ${\n  /* v8 ignore next -- @preserve */\n  ({ theme }) => theme.color\n};`;",
    );
}

#[test]
fn test_comment_at_top_of_file() {
    use oxc_allocator::Allocator;
    use oxc_ast::CommentPlacement;
    use oxc_codegen::Codegen;
    use oxc_parser::Source;
    use oxc_span::SourceType;
    let source_type = SourceType::mjs();
    let allocator = Allocator::default();
    let mut ret = Source::from_str("export{} /** comment */", source_type, &allocator).parse();
    // Move comment to top of the file.
    ret.program.comments[0].node_id.set(Some(ret.program.node_id()));
    ret.program.comments[0].placement = CommentPlacement::Leading;
    let code = Codegen::new().build(&ret.program).code;
    assert_eq!(code, "/** comment */ export {};\n");
}

#[test]
fn test_html_closing_annotation_after_code() {
    use oxc_allocator::Allocator;
    use oxc_codegen::{Codegen, CodegenOptions};
    use oxc_parser::Source;
    use oxc_span::SourceType;

    let allocator = Allocator::default();
    let source_type = SourceType::script();
    for (source, pretty_delimiter, minified_delimiter) in [
        ("foo();\n--> @__NO_SIDE_EFFECTS__\nfunction f() {}", "-->", "//"),
        ("if (true)\n--> @__NO_SIDE_EFFECTS__\nfunction f() {}", "//", "//"),
        ("label:\n--> @__NO_SIDE_EFFECTS__\nfunction f() {}", "//", "//"),
        ("--> @__NO_SIDE_EFFECTS__\nfunction f() {}", "-->", "-->"),
        ("{\n--> @__NO_SIDE_EFFECTS__\nfunction f() {}\n}", "-->", "//"),
    ] {
        let ret = Source::from_str(source, source_type, &allocator).parse();
        assert!(ret.diagnostics.is_empty(), "Invalid source: {source}");

        for minify in [false, true] {
            let options = CodegenOptions { minify, ..CodegenOptions::default() };
            let code = Codegen::new().with_options(options.clone()).build(&ret.program).code;
            let reparsed = Source::from_str(&code, source_type, &allocator).parse();
            assert!(reparsed.diagnostics.is_empty(), "Invalid output: {code}");
            let expected_comment = if minify { minified_delimiter } else { pretty_delimiter };
            assert!(code.contains(&format!("{expected_comment} @__NO_SIDE_EFFECTS__\n")));
            let second = Codegen::new().with_options(options).build(&reparsed.program).code;
            assert_eq!(code, second);
        }
    }
}

#[test]
fn unit() {
    test_same("<div>{/* Hello */}</div>;\n");
    // A comment-only JSX expression container must not leak a leading space onto
    // the following statement's indent.
    test_same("x = <div>{/* Hello */}</div>;\ny = 1;\n");
    // https://github.com/oxc-project/oxc/issues/17266
    test("console.log(<div x={/*before*/ x} />)", "console.log(<div x={/*before*/ x} />);\n");
    test(
        "console.log(<div x={/*before*/ \"y\"} />)",
        "console.log(<div x={/*before*/ \"y\"} />);\n",
    );
    test("console.log(<div x={/*before*/ true} />)", "console.log(<div x={/*before*/ true} />);\n");
    test("console.log(<div {/*before*/ ...x} />)", "console.log(<div {/*before*/ ...x} />);\n");
    test("console.log(<div>{/*before*/ x}</div>)", "console.log(<div>{/*before*/ x}</div>);\n");
    test("console.log(<>{/*before*/ x}</>)", "console.log(<>{/*before*/ x}</>);\n");
    // https://lingui.dev/ref/macro#definemessage
    test("const message = /*i18n*/{};", "const message = (/*i18n*/ {});\n");
    test("function foo() { return /*i18n*/ {} }", "function foo() {\n\treturn (/*i18n*/ {});\n}\n");

    test_same("export { /** @deprecated */ parseAst } from \"rolldown/parseAst\";\n");
    test_same("export { /** @deprecated */ parseAst };\n");
    test_same("export { parseAst as /** @deprecated */ b } from \"rolldown/parseAst\";\n");
    test_same("export { parseAst as /** @deprecated */ b };\n");
}

pub mod misc_comments {
    use crate::snapshot;

    #[test]
    fn comment() {
        let cases = vec!["/** block1 */ /** block2 */\nfunction foo() {}\n"];

        snapshot("misc_comments", &cases);
    }
}

pub mod jsdoc {
    use crate::snapshot;

    #[test]
    fn comment() {
        let cases = vec![
            r"
/**
 * Top level
 *
 * @module
 */

/** This is a description of the foo function. */
function foo() {
}

/**
 * Preserve newline
 */

/**
 * Represents a book.
 * @constructor
 * @param {string} title - The title of the book.
 * @param {string} author - The author of the book.
 */
function Book(title, author) {
}

/** Class representing a point. */
class Point {
    /**
     * Preserve newline
     */

    /**
     * Create a point.
     * @param {number} x - The x value.
     * @param {number} y - The y value.
     */
    constructor(x, y) {
    }

    /**
     * Get the x value.
     * @return {number} The x value.
     */
    getX() {
    }

    /**
     * Get the y value.
     * @return {number} The y value.
     */
    getY() {
    }

    /**
     * Convert a string containing two comma-separated numbers into a point.
     * @param {string} str - The string containing two comma-separated numbers.
     * @return {Point} A Point object.
     */
    static fromString(str) {
    }
}

/** Class representing a point. */
const Point = class {
}

/**
 * Shirt module.
 * @module my/shirt
 */

/** Button the shirt. */
exports.button = function() {
};

/** Unbutton the shirt. */
exports.unbutton = function() {
};

this.Book = function(title) {
    /** The title of the book. */
    this.title = title;
}
// https://github.com/oxc-project/oxc/issues/6006
export enum DefinitionKind {
  /**
   * Definition is a referenced variable.
   *
   * @example defineSomething(foo)
   */
  Reference = 'Reference',
  /**
   * Definition is a `ObjectExpression`.
   *
   * @example defineSomething({ ... })
   */
  Object = 'Object',
  /**
   * Definition is TypeScript interface.
   *
   * @example defineSomething<{ ... }>()
   */
  TS = 'TS',
}
export type TSTypeLiteral = {
    /**
     * Comment
     */
    foo: string
}
",
        ];

        snapshot("jsdoc", &cases);
    }
}

pub mod coverage {
    use oxc_allocator::Allocator;
    use oxc_codegen::{Codegen, CodegenOptions, CommentOptions};
    use oxc_parser::Source;
    use oxc_span::SourceType;

    use crate::snapshot;

    fn codegen_after_removing_first_statement(source_text: &str) -> String {
        codegen_after_removing_first_statement_with_options(source_text, CodegenOptions::default())
    }

    fn codegen_after_removing_first_statement_with_options(
        source_text: &str,
        options: CodegenOptions,
    ) -> String {
        let allocator = Allocator::default();
        let ret = Source::from_str(source_text, SourceType::ts(), &allocator).parse();
        assert!(ret.diagnostics.is_empty());
        let mut program = ret.program;
        program.body.remove(0);
        Codegen::new().with_options(options).build(&program).code
    }

    #[test]
    fn preserve_file_coverage_comment_when_anchor_is_removed() {
        // https://github.com/oxc-project/oxc/issues/23667
        for comment in [
            "/* v8 ignore file */",
            "// v8 ignore file",
            "/* v8 ignore file -- @preserve */",
            "/* istanbul ignore file */",
            "// istanbul ignore file -- generated",
        ] {
            let source_text =
                format!("{comment}\nimport type {{ Foo }} from './types';\nexport default {{}};");
            assert_eq!(
                codegen_after_removing_first_statement(&source_text),
                format!("{comment}\nexport default {{}};\n")
            );
        }
    }

    #[test]
    fn preserve_file_coverage_comment_when_only_anchor_is_removed() {
        for comment in ["/* v8 ignore file */", "// istanbul ignore file -- generated"] {
            let source_text = format!("{comment}\nconst removed = 1;");
            assert_eq!(
                codegen_after_removing_first_statement(&source_text),
                format!("{comment}\n")
            );
        }
    }

    #[test]
    fn preserve_file_coverage_comment_after_hashbang_when_anchor_is_removed() {
        let source_text =
            "#!/usr/bin/env node\n/* v8 ignore file */\nconst removed = 1;\nsurvivor();";
        assert_eq!(
            codegen_after_removing_first_statement(source_text),
            "#!/usr/bin/env node\n/* v8 ignore file */\nsurvivor();\n"
        );
    }

    #[test]
    fn respect_disabled_annotation_comments_when_anchor_is_removed() {
        let source_text = "/* v8 ignore file */\nconst removed = 1;\nsurvivor();";
        let options = CodegenOptions {
            comments: CommentOptions { annotation: false, ..CommentOptions::default() },
            ..CodegenOptions::default()
        };
        assert_eq!(
            codegen_after_removing_first_statement_with_options(source_text, options),
            "survivor();\n"
        );
    }

    #[test]
    fn do_not_apply_coverage_comment_to_next_statement_when_anchor_is_removed() {
        for comment in [
            "/* v8 ignore next */",
            "/* v8 ignore filename */",
            "/* c8 ignore next */",
            "/* istanbul ignore next */",
            "/* node:coverage disable */",
        ] {
            let source_text = format!("{comment}\nconst removed = 1;\nsurvivor();");
            assert_eq!(codegen_after_removing_first_statement(&source_text), "survivor();\n");
        }
    }

    #[test]
    fn comment() {
        let cases = vec![
            "/* v8 ignore next */ x",
            "/* v8 ignore next 2 */ x",
            "/* v8 ignore start */ x",
            "/* v8 ignore stop */ x",
            "/* v8 ignore if */ x",
            "/* v8 ignore else */ x",
            "/* v8 ignore file */ x",
            "/* c8 ignore next */ x",
            "/* c8 ignore next 2 */x ",
            "/* c8 ignore start */ x",
            "/* c8 ignore stop */ x",
            "/* node:coverage disable */ x",
            "/* node:coverage enable */ x",
            "/* node:coverage ignore next */ x",
            "/* node:coverage ignore next 2 */ x",
            "/* istanbul ignore if */ x",
            "/* istanbul ignore else */ x",
            "/* istanbul ignore next */ x",
            "/* istanbul ignore file */ x",
            "try { something(); }
/* istanbul ignore next */
catch(e) {
  // should never happen
}
",
            // Inline comment between catch param and body
            "try { console.log('test'); }
catch (err) /* v8 ignore next */ { console.error(err); }",
            // Multiple comments between catch param and body
            "try { something(); }
catch (err) /* c8 ignore next */ /* istanbul ignore next */ { handle(err); }",
            // Line comment between catch param and body.
            "try { something(); }
catch (err) // v8 ignore next
{ handle(err); }",
            // Coverage comment before ConditionalExpression alternate
            // https://github.com/oxc-project/oxc/issues/20549
            "const a = Math.random() ? 1 : /* istanbul ignore next */ 2;",
            // Coverage comment between SwitchStatement cases
            // https://github.com/oxc-project/oxc/issues/20549
            "switch (Math.random()) {
  case 0.5: break;
  /* istanbul ignore next */
  default: break;
}",
            // Coverage comment before ObjectExpression property
            // https://github.com/oxc-project/oxc/issues/21302
            "const obj = {
  a: () => 1,
  /* v8 ignore next */
  b: () => 2,
}",
            // Coverage comment before single ObjectExpression property
            "const obj = { /* v8 ignore next */ a: () => 1 }",
            // Coverage comment before the first ObjectExpression property
            "const obj = {
  /* v8 ignore next */
  a: () => 1,
  b: () => 2,
}",
            // Coverage comment before a SpreadElement in ObjectExpression
            "const obj = {
  a: 1,
  /* v8 ignore next */
  ...rest,
}",
        ];

        snapshot("coverage", &cases);
    }
}

pub mod legal {
    use oxc_codegen::{CodegenOptions, CommentOptions, LegalComment};

    use crate::{codegen_options, snapshot, snapshot_options};

    fn cases() -> Vec<&'static str> {
        vec![
            "/* @license */\n/* @license */\nfoo;bar;",
            "/* @license */\n/* @preserve */\nfoo;bar;",
            "/* @license */\n//! KEEP\nfoo;bar;",
            "/* @license */\n/*! KEEP */\nfoo;bar;",
            "/* @license *//*! KEEP */\nfoo;bar;",
            "function test() {
    /*
    * @license
    * Copyright notice 2
    */
    bar;
}",
            "function bar() { var foo; /*! #__NO_SIDE_EFFECTS__ */ function baz() { } }",
            "function foo() {
	(() => {
		/**
		 * @preserve
		 */
	})();
	/**
	 * @preserve
	 */
}
/**
 * @preserve
 */",
            "/**
* @preserve
*/
",
            // Issue #14953: legal comments above directives
            "/*!\n * legal comment\n */\n\n\"use strict\";\n\nexport const foo = 'foo';",
        ]
    }

    #[test]
    fn legal_inline_comment() {
        snapshot("legal_inline_comments", &cases());
    }

    #[test]
    fn inline_licenses_survive_removed_and_missing_owners_in_source_order() {
        use oxc_allocator::Allocator;
        use oxc_codegen::Codegen;
        use oxc_parser::Source;
        use oxc_span::SourceType;

        let allocator = Allocator::default();
        let source = "/*! first */\n// gone\na();\n/*! second */\nb();\n/*! third */\nc();";
        let mut program = Source::from_str(source, SourceType::mjs(), &allocator).parse().program;
        program.body.remove(0);
        program.comments[2].node_id.set(None);
        assert_eq!(
            Codegen::new().build(&program).code,
            "b();\n/*! third */\nc();\n/*! first */\n/*! second */\n"
        );
    }

    #[test]
    fn legal_eof_comment() {
        let options = CodegenOptions {
            comments: CommentOptions { legal: LegalComment::Eof, ..CommentOptions::default() },
            ..CodegenOptions::default()
        };
        snapshot_options("legal_eof_comments", &cases(), &options);
    }

    #[test]
    fn legal_eof_minify_comment() {
        let options = CodegenOptions {
            minify: true,
            comments: CommentOptions { legal: LegalComment::Eof, ..CommentOptions::default() },
            ..CodegenOptions::default()
        };
        snapshot_options("legal_eof_minify_comments", &cases(), &options);
    }

    #[test]
    fn legal_linked_comment() {
        let options = CodegenOptions {
            comments: CommentOptions {
                legal: LegalComment::Linked(String::from("test.js")),
                ..CommentOptions::default()
            },
            ..CodegenOptions::default()
        };
        snapshot_options("legal_linked_comments", &cases(), &options);
    }

    #[test]
    fn legal_external_comment() {
        let options = CodegenOptions {
            comments: CommentOptions { legal: LegalComment::External, ..CommentOptions::default() },
            ..CodegenOptions::default()
        };
        let code = "/* @license */\n/* @preserve */\nfoo;\n";
        let ret = codegen_options(code, &options);
        assert_eq!(ret.code, "foo;\n");
        assert_eq!(ret.legal_comments[0].content_span().source_text(code), " @license ");
        assert_eq!(ret.legal_comments[1].content_span().source_text(code), " @preserve ");
    }

    #[test]
    fn legal_jsdoc_comment_moved_once() {
        let code = "/** @preserve */\nfoo;\n";
        for legal in [LegalComment::External, LegalComment::Linked(String::from("test.js"))] {
            let options = CodegenOptions {
                comments: CommentOptions { legal, ..CommentOptions::default() },
                ..CodegenOptions::default()
            };
            let ret = codegen_options(code, &options);
            assert!(!ret.code.contains("@preserve"), "{}", ret.code);
            assert_eq!(ret.legal_comments.len(), 1);
            assert_eq!(ret.legal_comments[0].content_span().source_text(code), "* @preserve ");
        }
    }
}

pub mod pure {
    use oxc_allocator::Allocator;
    use oxc_parser::Source;
    use oxc_span::SourceType;

    use crate::{codegen, snapshot, test};

    #[test]
    fn annotate_comment() {
        let cases = vec![
            r"
x([
  /* #__NO_SIDE_EFFECTS__ */ function() {},
  /* #__NO_SIDE_EFFECTS__ */ function y() {},
  /* #__NO_SIDE_EFFECTS__ */ function*() {},
  /* #__NO_SIDE_EFFECTS__ */ function* y() {},
  /* #__NO_SIDE_EFFECTS__ */ async function() {},
  /* #__NO_SIDE_EFFECTS__ */ async function y() {},
  /* #__NO_SIDE_EFFECTS__ */ async function*() {},
  /* #__NO_SIDE_EFFECTS__ */ async function* y() {},
])",
            r"
x([
  /* #__NO_SIDE_EFFECTS__ */ y => y,
  /* #__NO_SIDE_EFFECTS__ */ () => {},
  /* #__NO_SIDE_EFFECTS__ */ (y) => (y),
  /* #__NO_SIDE_EFFECTS__ */ async y => y,
  /* #__NO_SIDE_EFFECTS__ */ async () => {},
  /* #__NO_SIDE_EFFECTS__ */ async (y) => (y),
])",
            r"
x([
  /* #__NO_SIDE_EFFECTS__ */ y => y,
  /* #__NO_SIDE_EFFECTS__ */ () => {},
  /* #__NO_SIDE_EFFECTS__ */ (y) => (y),
  /* #__NO_SIDE_EFFECTS__ */ async y => y,
  /* #__NO_SIDE_EFFECTS__ */ async () => {},
  /* #__NO_SIDE_EFFECTS__ */ async (y) => (y),
])",
            r"
// #__NO_SIDE_EFFECTS__
function a() {}
// #__NO_SIDE_EFFECTS__
function* b() {}
// #__NO_SIDE_EFFECTS__
async function c() {}
// #__NO_SIDE_EFFECTS__
async function* d() {}
        ",
            r"
// #__NO_SIDE_EFFECTS__
function a() {}
// #__NO_SIDE_EFFECTS__
function* b() {}
// #__NO_SIDE_EFFECTS__
async function c() {}
// #__NO_SIDE_EFFECTS__
async function* d() {}
        ",
            r"
/* @__NO_SIDE_EFFECTS__ */ export function a() {}
/* @__NO_SIDE_EFFECTS__ */ export function* b() {}
/* @__NO_SIDE_EFFECTS__ */ export async function c() {}
/* @__NO_SIDE_EFFECTS__ */ export async function* d() {}",
            r"/* @__NO_SIDE_EFFECTS__ */ export function a() {}
/* @__NO_SIDE_EFFECTS__ */ export function* b() {}
/* @__NO_SIDE_EFFECTS__ */ export async function c() {}
/* @__NO_SIDE_EFFECTS__ */ export async function* d() {}
export default /* @__NO_SIDE_EFFECTS__ */ async function() {}
export default /* @__NO_SIDE_EFFECTS__ */ function() {}
        ",
            // Only "c0" and "c2" should have "no side effects" (Rollup only respects "const" and only for the first one)
            r"
/* #__NO_SIDE_EFFECTS__ */ export var v0 = function() {}, v1 = function() {}
/* #__NO_SIDE_EFFECTS__ */ export let l0 = function() {}, l1 = function() {}
/* #__NO_SIDE_EFFECTS__ */ export const c0 = function() {}, c1 = function() {}
/* #__NO_SIDE_EFFECTS__ */ export var v2 = () => {}, v3 = () => {}
/* #__NO_SIDE_EFFECTS__ */ export let l2 = () => {}, l3 = () => {}
/* #__NO_SIDE_EFFECTS__ */ export const c2 = () => {}, c3 = () => {}
        ",
            // Only "c0" and "c2" should have "no side effects" (Rollup only respects "const" and only for the first one)
            r"
/* #__NO_SIDE_EFFECTS__ */ var v0 = function() {}, v1 = function() {}
/* #__NO_SIDE_EFFECTS__ */ let l0 = function() {}, l1 = function() {}
/* #__NO_SIDE_EFFECTS__ */ const c0 = function() {}, c1 = function() {}
/* #__NO_SIDE_EFFECTS__ */ var v2 = () => {}, v3 = () => {}
/* #__NO_SIDE_EFFECTS__ */ let l2 = () => {}, l3 = () => {}
/* #__NO_SIDE_EFFECTS__ */ const c2 = () => {}, c3 = () => {}
        ",
            r"
isFunction(options)
? // #8326: extend call and options.name access are considered side-effects
  // by Rollup, so we have to wrap it in a pure-annotated IIFE.
  /*#__PURE__*/ (() =>
    extend({ name: options.name }, extraOptions, { setup: options }))()
: options
                ",
            r"isFunction(options) ? /*#__PURE__*/ (() => extend({ name: options.name }, extraOptions, { setup: options }))() : options;
        ",
            r"
const obj = {
  props: /*#__PURE__*/ extend({}, TransitionPropsValidators, {
    tag: String,
    moveClass: String,
  }),
};
const p = /*#__PURE__*/ Promise.resolve();
        ",
            r"
const staticCacheMap = /*#__PURE__*/ new WeakMap()
        ",
            r#"
const builtInSymbols = new Set(
  /*#__PURE__*/
  Object.getOwnPropertyNames(Symbol)
    .filter(key => key !== "arguments" && key !== "caller")
)
        "#,
            "(/* @__PURE__ */ new Foo()).bar();\n",
            "(/* @__PURE__ */ Foo()).bar();\n",
            "(/* @__PURE__ */ new Foo())['bar']();\n",
            "(/* @__PURE__ */ Foo())['bar']();\n",
            // https://github.com/oxc-project/oxc/issues/4843
            r"
/* #__NO_SIDE_EFFECTS__ */
const defineSSRCustomElement = /* @__NO_SIDE_EFFECTS__ */ (
  options,
  extraOptions,
) => {
  return /* @__PURE__ */ defineCustomElement(options, extraOptions, hydrate);
};
        ",
            // Range leading comments
            r"
const defineSSRCustomElement = () => {
  return /* @__PURE__ */ /* @__NO_SIDE_EFFECTS__ */ /* #__NO_SIDE_EFFECTS__ */ defineCustomElement(options, extraOptions, hydrate);
};
        ",
            "
        const Component = // #__PURE__
        React.forwardRef((props, ref) => {});
        ",
            // Copy from <https://github.com/rolldown-rs/rolldown/blob/v0.14.0/crates/rolldown/tests/esbuild/dce/remove_unused_pure_comment_calls/entry.js>
            "
        function bar() {}
        let bare = foo(bar);

        let at_yes = /* @__PURE__ */ foo(bar);
        let at_no = /* @__PURE__ */ foo(bar());
        let new_at_yes = /* @__PURE__ */ new foo(bar);
        let new_at_no = /* @__PURE__ */ new foo(bar());

        let nospace_at_yes = /*@__PURE__*/ foo(bar);
        let nospace_at_no = /*@__PURE__*/ foo(bar());
        let nospace_new_at_yes = /*@__PURE__*/ new foo(bar);
        let nospace_new_at_no = /*@__PURE__*/ new foo(bar());

        let num_yes = /* #__PURE__ */ foo(bar);
        let num_no = /* #__PURE__ */ foo(bar());
        let new_num_yes = /* #__PURE__ */ new foo(bar);
        let new_num_no = /* #__PURE__ */ new foo(bar());

        let nospace_num_yes = /*#__PURE__*/ foo(bar);
        let nospace_num_no = /*#__PURE__*/ foo(bar());
        let nospace_new_num_yes = /*#__PURE__*/ new foo(bar);
        let nospace_new_num_no = /*#__PURE__*/ new foo(bar());

        let dot_yes = /* @__PURE__ */ foo(sideEffect()).dot(bar);
        let dot_no = /* @__PURE__ */ foo(sideEffect()).dot(bar());
        let new_dot_yes = /* @__PURE__ */ new foo(sideEffect()).dot(bar);
        let new_dot_no = /* @__PURE__ */ new foo(sideEffect()).dot(bar());

        let nested_yes = [1, /* @__PURE__ */ foo(bar), 2];
        let nested_no = [1, /* @__PURE__ */ foo(bar()), 2];
        let new_nested_yes = [1, /* @__PURE__ */ new foo(bar), 2];
        let new_nested_no = [1, /* @__PURE__ */ new foo(bar()), 2];

        let single_at_yes = // @__PURE__
                foo(bar);
        let single_at_no = // @__PURE__
                foo(bar());
        let new_single_at_yes = // @__PURE__
                new foo(bar);
        let new_single_at_no = // @__PURE__
                new foo(bar());

        let single_num_yes = // #__PURE__
                foo(bar);
        let single_num_no = // #__PURE__
                foo(bar());
        let new_single_num_yes = // #__PURE__
                new foo(bar);
        let new_single_num_no = // #__PURE__
                new foo(bar());

        let bad_no = /* __PURE__ */ foo(bar);
        let new_bad_no = /* __PURE__ */ new foo(bar);

        let parens_no = (/* @__PURE__ */ foo)(bar);
        let new_parens_no = new (/* @__PURE__ */ foo)(bar);

        let exp_no = /* @__PURE__ */ foo() ** foo();
        let new_exp_no = /* @__PURE__ */ new foo() ** foo();
        ",
            "{ /* @__PURE__ */ (function() {})(); }",
            "{ /* @__PURE__ */ (() => {})(); }",
            "
void /* @__PURE__ */ function() {}();
typeof /* @__PURE__ */ function() {}();
! /* @__PURE__ */ function() {}();
delete /* @__PURE__ */ (() => {})();",
            "const Foo = /* @__PURE__ */ (((() => {})()))",
            "const Foo = /* @__PURE__ */ (() => { })() as unknown as { new (): any }",
            "const Foo = /* @__PURE__ */ (() => {})() satisfies X",
            "const Foo = /* @__PURE__ */ (() => {})()<X>",
            "const Foo = /* @__PURE__ */ <Foo>(() => {})()!",
            "const Foo = /* @__PURE__ */ <Foo>(() => {})()! as X satisfies Y",
            // https://github.com/oxc-project/oxc/issues/17670 - annotation before parenthesized arrow function
            r"/* @__NO_SIDE_EFFECTS__ */ ((options, extraOptions) => {
  return defineCustomElement(options, extraOptions, hydrate);
})",
            r"/* @__NO_SIDE_EFFECTS__ */ ((x) => x)",
            r"/* @__NO_SIDE_EFFECTS__ */ (function() {})",
            r"/* @__NO_SIDE_EFFECTS__ */ (function foo() {})",
        ];

        snapshot("pure_comments", &cases);
    }

    /// <https://github.com/oxc-project/oxc/issues/20334>
    #[test]
    fn drop_not_applied_annotations() {
        let cases = [
            ("/*#__PURE__*/ (a(), b())", "a(), b();\n"),
            ("x = /*#__PURE__*/ 1", "x = 1;\n"),
            ("/*#__PURE__*/ function f(){}", "function f() {}\n"),
            ("/*#__PURE__*/ x; /*#__PURE__*/ a()", "x;\n/*#__PURE__*/ a();\n"),
            ("/*#__PURE__*/ a()", "/*#__PURE__*/ a();\n"),
            ("(/*#__PURE__*/ a()).b", "(/*#__PURE__*/ a()).b;\n"),
            ("/*#__NO_SIDE_EFFECTS__*/ (a(), b())", "a(), b();\n"),
            ("/*#__NO_SIDE_EFFECTS__*/ let f = () => {}", "let f = () => {};\n"),
            // Without its `as`, the function expression would take the annotation.
            ("/*#__NO_SIDE_EFFECTS__*/ (function f() {} as any)", "(function f() {}) as any;\n"),
            (
                "/*#__NO_SIDE_EFFECTS__*/ function f() {}",
                "/*#__NO_SIDE_EFFECTS__*/\nfunction f() {}\n",
            ),
        ];
        for (source, expected) in cases {
            test(source, expected);
            crate::test_idempotency(source);
            // Parse → print → parse applies no annotation the source did not.
            assert_eq!(
                applied_annotations(source),
                applied_annotations(&codegen(source)),
                "for source: {source}"
            );
        }
    }

    #[test]
    fn unapplied_annotations_do_not_affect_the_next_module() {
        for (source, entry) in [
            ("/*#__PURE__*/ globalThis.foo;", "console.log('must stay');"),
            (
                "/* #__NO_SIDE_EFFECTS__ */ globalThis.foo;",
                "function run(){ console.log('must stay') } run();",
            ),
        ] {
            let dependency = codegen(source);
            assert_eq!(applied_annotations(&format!("{dependency}\n{entry}")), 0, "{dependency}");
        }
    }

    #[test]
    fn cleared_annotations_do_not_affect_the_next_module() {
        use oxc_ast::ast::{Expression, Statement};
        use oxc_codegen::Codegen;

        let allocator = Allocator::default();
        let source = "/* @__NO_SIDE_EFFECTS__ */ function local(){return 1} eval('local = () => console.log(123)'); /* #__PURE__ */ local();";
        let mut program = Source::from_str(source, SourceType::mjs(), &allocator).parse().program;
        let Statement::FunctionDeclaration(function) = &mut program.body[0] else { unreachable!() };
        assert!(function.pure);
        function.pure = false;
        let Statement::ExpressionStatement(stmt) = &mut program.body[2] else { unreachable!() };
        let Expression::CallExpression(call) = &mut stmt.expression else { unreachable!() };
        assert!(call.pure);
        call.pure = false;

        for minify in [false, true] {
            let mut options = crate::default_options();
            options.minify = minify;
            let dependency = Codegen::new().with_options(options).build(&program).code;
            for entry in
                ["console.log('must stay');", "function run(){ console.log('entry') } run();"]
            {
                assert_eq!(
                    applied_annotations(&format!("{dependency}\n{entry}")),
                    0,
                    "{dependency}"
                );
            }
        }
    }

    fn applied_annotations(source_text: &str) -> usize {
        let allocator = Allocator::default();
        let ret = Source::from_str(source_text, SourceType::tsx(), &allocator).parse();
        assert!(ret.diagnostics.is_empty(), "for source: {source_text}");
        ret.program.comments.iter().filter(|c| c.is_pure() || c.is_no_side_effects()).count()
    }
}

pub mod options {
    use oxc_codegen::{CodegenOptions, CommentOptions, LegalComment};

    use crate::codegen_options;

    #[test]
    fn test() {
        let code = "
//! Top Legal Comment
/** JSDoc Legal Comment @license */
function foo() {
    /** JSDoc Comment */
    function bar() {
        /* #__PURE__ */ x();
    }
    function baz() {
        //! Function Legal Comment
    }
    x(/* Normal Comment */);
    x(/** Call Expression Jsdoc Comment */ token);
}";

        for normal in [true, false] {
            for jsdoc in [true, false] {
                for annotation in [true, false] {
                    for legal in [LegalComment::Inline, LegalComment::Eof, LegalComment::None] {
                        let options = CodegenOptions {
                            comments: CommentOptions {
                                normal,
                                jsdoc,
                                annotation,
                                legal: legal.clone(),
                            },
                            ..CodegenOptions::default()
                        };
                        let printed = codegen_options(code, &options).code;

                        if normal {
                            assert!(printed.contains("Normal Comment"));
                        } else {
                            assert!(!printed.contains("Normal Comment"));
                        }

                        if jsdoc {
                            assert!(printed.contains("JSDoc Comment"));
                            assert!(printed.contains("Call Expression Jsdoc Comment"));
                        } else {
                            assert!(!printed.contains("JSDoc Comment"));
                            assert!(!printed.contains("Call Expression Jsdoc Comment"));
                        }

                        if annotation {
                            assert!(printed.contains("__PURE__"));
                        } else {
                            assert!(!printed.contains("__PURE__"));
                        }

                        if legal.is_none() {
                            assert!(!printed.contains("Top Legal Comment"));
                            assert!(!printed.contains("Function Legal Comment"));
                            assert!(!printed.contains("JSDoc Legal Comment"));
                        } else {
                            assert!(printed.contains("Top Legal Comment"));
                            assert!(printed.contains("Function Legal Comment"));
                            assert!(printed.contains("JSDoc Legal Comment"));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn test_pure_comment_on_object_idempotency() {
    test_idempotency("export const X = /* @__PURE__ */ { a: 1 };");
}

#[test]
fn test_inline_legal_comment_in_function_body_is_idempotent() {
    test_idempotency(
        "function isPunctuator(ch) {\n\treturn ch === 33/*!*/ || ch === 37/*%*/;\n}\n",
    );
}

#[test]
fn test_legal_comment_after_code_minify_with_comments_idempotency() {
    use oxc_codegen::{CodegenOptions, CommentOptions};

    test_idempotency_options(
        "foo();/**
* @license MIT
**//*! #__NO_SIDE_EFFECTS__ */function bar(){}",
        &CodegenOptions {
            minify: true,
            comments: CommentOptions::default(),
            source_map_path: Some("test.js".into()),
            ..CodegenOptions::default()
        },
    );
}

#[test]
fn test_comment_inside_parenthesized_expression_with_pife_arrow() {
    test_idempotency("export const x = foo ? bar : (\n  // comment\n  (a, b) => a + b\n);");
}

#[test]
fn test_comment_inside_double_parenthesized_pife_arrow() {
    test_idempotency("const x = foo ? bar : ( ( ( a ) => a ) );");
}

// A leading comment on the statement which closes the directive prologue was dropped, because the
// paren-protecting path prints that statement itself instead of going through its printer.
#[test]
fn test_comment_on_paren_protected_prologue_boundary() {
    test_same("// leading comment\n(\"use strict\");\nfoo();\n");
    test_same("\"use asm\";\n// leading comment\n(\"use strict\");\nfoo();\n");
    test(
        "\"use strict\" /* a */; /* b */\n(\"use strict\"); // end\nfoo();",
        "\"use strict\" /* a */; /* b */\n(\"use strict\"); // end\nfoo();\n",
    );
    test_same("(\"use strict\" // inner\n);\nfoo();\n");
    test_same("((\"text\" /* inner */) /* outer */);\nfoo();\n");
    test_with_parse_options(
        "(\"text\" /* inside */) /* outside */; // after\nfoo();",
        "(\"text\" /* inside */ /* outside */); // after\nfoo();\n",
        oxc_parser::ParseOptions { preserve_parens: false, ..Default::default() },
    );
}

#[test]
fn test_block_comment_indentation() {
    let source = "function f() {\n  /**\n* @example\n     *   g();\n */\n  h();\n}";
    test(source, "function f() {\n\t/**\n\t * @example\n\t *   g();\n\t */\n\th();\n}\n");
    test_idempotency(source);
    test_same("/*\n * first\n   second\n */\n");
    test_same(
        "/** @example\n    if (ok) {\n      f();\n    }\n*/\nexport declare function f(): void;\n",
    );
    let nested = "function f() {\n\t/* first\n\t   second\n\t */\n\tg();\n}\n";
    test_same(nested);
    test_idempotency(nested);

    test(
        "function f() {\n  /** λ\r\n* one\u{2028}    * </script>\r  last line\n*/\n  g();\n}",
        "function f() {\n\t/** λ\n* one\n    * <\\/script>\n  last line\n*/\n\tg();\n}\n",
    );
    for count in [31, 32, 33] {
        let lines = "    * item\n".repeat(count);
        let aligned = " * item\n".repeat(count);
        test(&format!("/**\n{lines}*/"), &format!("/**\n{aligned} */"));
        test_same(&format!("/*\n{lines}  last line\n*/\n"));
    }
}

#[test]
fn test_block_comment_line_terminators() {
    test("/* a…b—c\u{2028}d…e\u{2029}f */", "/* a…b—c\nd…e\nf */");
    for separator in ["\u{2028}", "\u{2029}", "\n", "\r", "\r\n"] {
        let source = format!("function f(){{return (/* first{separator}second */ {{}});}}");
        test(&source, "function f() {\n\treturn (/* first\nsecond */ {});\n}\n");
        test_idempotency(&source);
        let source = format!("/**{separator}* first{separator}  */");
        test(&source, "/**\n * first\n */");
    }
    for separator in ["", "\u{2027}", "\u{202a}", "\u{00a0}"] {
        let source = format!("function f(){{return (/* first{separator}second */ {{}});}}");
        test(
            &source,
            &format!("function f() {{\n\treturn (/* first{separator}second */ {{}});\n}}\n"),
        );
        test_idempotency(&source);
    }
}

#[test]
fn test_no_inline_annotations() {
    use oxc_codegen::{CodegenOptions, CommentOptions};

    test_same("/* #__NOINLINE__ */ /* @__NOINLINE__ */ f();\n");
    test_idempotency("use(/* #__NOINLINE__ */ /* @__NOINLINE__ */ ((f())));");
    let arrow = "const fn = () => /* @__NOINLINE__ */ ({ method() {} }).method();";
    test_idempotency(arrow);
    let options = CodegenOptions {
        minify: true,
        comments: CommentOptions { normal: false, ..CommentOptions::default() },
        ..CodegenOptions::default()
    };
    test_options(
        "use(/* #__NOINLINE__ */ /* @__NOINLINE__ */ ((f())));",
        "use(\n/* #__NOINLINE__ */\n/* @__NOINLINE__ */\nf());",
        options.clone(),
    );
    crate::tester::test_options(
        arrow,
        "const fn=()=>/* @__NOINLINE__ */({method(){}}).method();",
        options.clone(),
    );
    crate::tester::test_options(
        "function f() { return (// #__NOINLINE__\ng()) }",
        "function f(){return(\n// #__NOINLINE__\ng())}",
        options.clone(),
    );
    crate::tester::test_options(
        "use(/* #__NOINLINE__ */ ((f())));",
        "use(\n/* #__NOINLINE__ */\nf());",
        options.clone(),
    );
    crate::tester::test_options(
        "use(/* @__NOINLINE__ */ (f?.()), /* #__NOINLINE__ */ ((obj?.f())));",
        "use(\n/* @__NOINLINE__ */\nf?.(),\n/* #__NOINLINE__ */\nobj?.f());",
        options.clone(),
    );
    crate::tester::test_options(
        "use(/* @__NOINLINE__ */ (f?.()).x, /* @__NOINLINE__ */ (f?.().x));",
        "use(\n/* @__NOINLINE__ */\n(f?.()).x,\n/* @__NOINLINE__ */\nf?.().x);",
        options.clone(),
    );
    crate::tester::test_options(
        "x / /*#__NOINLINE__*/ f();",
        "x/ /*#__NOINLINE__*/f();",
        options.clone(),
    );
    crate::tester::test_options(
        "/*#__NOINLINE__*/ /* @__PURE__ */ f();",
        "/*#__NOINLINE__*//* @__PURE__ */ f();",
        options.clone(),
    );
    crate::tester::test_options(
        "/* @__NOINLINE__ */ f();",
        "f();",
        CodegenOptions {
            comments: CommentOptions { annotation: false, ..CommentOptions::default() },
            ..options
        },
    );
}

#[test]
fn test_reordered_and_duplicate_span_statement_comment_ownership() {
    use oxc_allocator::{Allocator, CloneIn};
    use oxc_codegen::Codegen;
    use oxc_parser::Source;
    use oxc_span::SourceType;

    let allocator = Allocator::default();
    let ret = Source::from_str("// first\na();\n// second\nb();\n", SourceType::tsx(), &allocator)
        .parse();
    assert!(ret.diagnostics.is_empty(), "Parse errors: {:?}", ret.diagnostics);

    let mut program = ret.program;
    program.body.swap(0, 1);
    let duplicate = program.body[0].clone_in(&allocator);
    program.body.insert(0, duplicate);

    let code = Codegen::new().with_options(crate::default_options()).build(&program).code;
    assert_eq!(code, "b();\n// second\nb();\n// first\na();\n");
}

#[test]
fn test_applied_repeated_annotations() {
    test_same("/*#__PURE__*/ /*@__PURE__*/ a();\n");
    test_idempotency("/*#__PURE__*/ /*@__PURE__*/ a()");
    test(
        "/*#__NO_SIDE_EFFECTS__*/ /*@__NO_SIDE_EFFECTS__*/ function f() {}",
        "/*#__NO_SIDE_EFFECTS__*/\n/*@__NO_SIDE_EFFECTS__*/\nfunction f() {}\n",
    );
    test_idempotency("/*#__NO_SIDE_EFFECTS__*/ /*@__NO_SIDE_EFFECTS__*/ function f() {}");
}
