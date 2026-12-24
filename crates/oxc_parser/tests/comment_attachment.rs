//! Snapshot tests for how the parser attaches comments to AST nodes.
//!
//! Each case shows the input followed by one entry per comment. The arrow points
//! to the comment's placement and the kind and source text of its target node.

#![cfg(not(miri))]

use std::fmt::Write;

use rustc_hash::FxHashMap;

use oxc_allocator::Allocator;
use oxc_ast::{AstKind, AstType};
use oxc_ast_visit::Visit;
use oxc_parser::{ParseOptions, Source};
use oxc_span::{GetSpan, SourceType, Span};
use oxc_syntax::node::NodeId;

#[derive(Default)]
struct Nodes(FxHashMap<NodeId, (AstType, Span)>);

impl<'a> Visit<'a> for Nodes {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        self.0.insert(kind.node_id(), (kind.ty(), kind.span()));
    }
}

fn attach(source: &str, source_type: SourceType, preserve_parens: bool) -> Vec<String> {
    let allocator = Allocator::default();
    let parsed = Source::from_str(source, source_type, &allocator)
        .parse_with_options(ParseOptions { preserve_parens, ..Default::default() });
    let mut nodes = Nodes::default();
    nodes.visit_program(&parsed.program);
    parsed
        .program
        .comments
        .iter()
        .map(|comment| {
            let (ty, span) = nodes.0[&comment.node_id.get().expect("comment has owner")];
            format!(
                "{} -> {:?} {ty:?} `{}`",
                comment.span.source_text(source),
                comment.placement,
                span.source_text(source)
            )
        })
        .collect()
}

#[derive(Default)]
struct Cases(String);

impl Cases {
    fn group(&mut self, name: &str) {
        writeln!(self.0, "##### {name}\n").unwrap();
    }

    fn add(&mut self, source: &str, source_type: SourceType) {
        self.add_with_parens(source, source_type, true);
    }

    fn add_with_parens(&mut self, source: &str, source_type: SourceType, preserve_parens: bool) {
        let language = match (source_type.is_typescript(), source_type.is_jsx()) {
            (true, true) => "tsx",
            (true, false) => "ts",
            (false, true) => "jsx",
            (false, false) => "js",
        };
        let unambiguous = if source_type.is_unambiguous() { " (unambiguous)" } else { "" };
        writeln!(self.0, "=== {language}{unambiguous} ===\n{source}\n---").unwrap();
        for line in attach(source, source_type, preserve_parens) {
            writeln!(self.0, "{line}").unwrap();
        }
        self.0.push('\n');
    }
}

#[test]
fn comment_attachment() {
    let mut cases = Cases::default();
    cases.group("statements");
    cases.add("/* only */", SourceType::mjs());
    cases.add("// a\nfoo(); // b\n/* c */ bar();\n// d", SourceType::mjs());
    cases.add("'use strict' /* d */;\n// next\nfoo", SourceType::mjs());

    cases.group("expressions");
    cases.add("foo(a, /* b */ b /* after b */, c)", SourceType::mjs());
    cases.add("let x = /* before */ 1 + /* mid */ 2;", SourceType::mjs());
    cases.add("`a${/* in */ b}c`", SourceType::mjs());
    cases.add("foo + /* comment */ (foo2)", SourceType::mjs());

    cases.group("stripped_parentheses");
    for source in [
        "foo + /* comment */ (foo2)",
        "foo + /* outer */ ((/* inner */ x + y) /* end */)",
        "(x) /* left */ + /* right */ (y)",
        "tag`${/* a */ (/* b */ x /* c */) /* d */}text${// e\n(y) // f\n}`",
        "f /* callee */ (/* a */ (x) /* b */, /* c */ (y) /* d */)",
        "f(x, /* outer */ (/* inner */\ny))",
        "f((x), // after comma\ny)",
        "if /* before */ ((x)) /* after */ f()",
        "class C { #x; f() { return #x in ((b) // c\n); } }",
        "a + /* @__PURE__ */ (f())",
    ] {
        cases.add_with_parens(source, SourceType::mjs(), false);
    }
    cases.add_with_parens("type T = /* before */ (A | B) /* after */;", SourceType::ts(), false);

    cases.group("before_tokens");
    cases.add("if (/* a */ x /* b */) {} while (y /* c */\n) {}", SourceType::mjs());
    cases.add("switch (x) { case /* a */ 1 /* b */: case 2 // c\n: }", SourceType::mjs());
    cases.add("a /* a */ + b * c /* c */ - d;", SourceType::mjs());
    cases.add("a /* a */ ? b /* b */ : c;", SourceType::mjs());
    cases.add("x = (/* a */ y /* b */); z = (/* c */ y, w /* d */);", SourceType::mjs());
    cases.add("(/* a */ (x) /* b */) /* c */ += /* d */ (y);", SourceType::mjs());
    cases.add("f(a, b /* b */); @dec(c /* c */) class C {}", SourceType::ts());
    cases.add("[a /* a */, , /* e */ , b]; ({ a: 1 /* b */, c });", SourceType::mjs());
    cases.add("[x /* x */, y] = z; ({ x /* x */, y } = z); f<A /* a */, B>(c);", SourceType::ts());

    cases.group("empty_containers");
    cases.add("function f(/* params */) { /* body */ }", SourceType::mjs());
    cases.add("const x = [/* empty */]; const y = {/* empty */};", SourceType::mjs());
    cases.add("class A { static /* s */ { /* in */ } }", SourceType::mjs());

    cases.group("jsx");
    cases.add("<div>{/* child */}<a /* attr */ b={c} /></div>", SourceType::jsx());

    cases.group("typescript");
    cases.add("type T = /* t */ string | /* n */ number;", SourceType::ts());
    cases.add("class A { /* before */ @dec /* after dec */ method() {} }", SourceType::ts());
    cases.add("new Foo /* a */ <T> /* b */ ();", SourceType::ts());
    cases.add("class A extends B/* a */<T>/* b */ {}", SourceType::ts());
    cases.add("class C implements I</* c */ A> extends B {}", SourceType::ts());

    cases.group("this_parameter");
    cases.add("function f(this: /* t */ P, /* b */ a: /* c */ T) {}", SourceType::ts());
    cases.add("function f(this: P,\n// a\na) {}", SourceType::ts());
    cases.add("function f(this: P, // t\n a, // a\n ...b) {}", SourceType::ts());
    cases.add("type F = (this: P, a: /* c */ T) => void;", SourceType::ts());
    cases.add(
        "interface I { m(this: P, a: /* m */ T): void; (this: P, a: /* c */ T): void }",
        SourceType::ts(),
    );

    cases.group("discarded_this_parameter");
    cases.add("type C = new (this: (a: A, // a\n b: B) => void) => object;", SourceType::ts());
    cases.add("interface I { new (this: (a: A, // a\n b: B) => void): I }", SourceType::ts());
    cases.add("const f = (this: (a: A, // a\n b: B) => void) => {};", SourceType::ts());

    cases.group("speculation_and_cover_grammar");
    cases.add("let f = (/* a */ a) => a; let g = (/* p */ b);", SourceType::mjs());
    cases.add("let f = <T,>(/* a */ a: T) => a; x = a < /* b */ b > c;", SourceType::ts());
    cases.add("({ a /* a */ = 1, b: /* b */ c } = d);", SourceType::mjs());
    cases.add("({a = /* @__PURE__ */ f() });", SourceType::mjs());
    cases.add("({a = f(x, /* c */ y) });", SourceType::mjs());
    cases.add("({ a = /* @__PURE__ */ f().x } = x);", SourceType::mjs());
    cases.add("[/* x */ x, ...rest /* rest */] = y;", SourceType::mjs());
    cases.add("import /* 1 */ source /* 2 */ x from 'x';", SourceType::mjs());
    cases.add("await /* a */ x; import 'y';", SourceType::unambiguous());

    cases.group("annotations");
    cases.add(
        "/* @__PURE__ */ foo(); /* #__NO_SIDE_EFFECTS__ */ function g() {}",
        SourceType::mjs(),
    );
    cases.add("x = /* @__PURE__ */ new Foo();", SourceType::mjs());
    cases.add("x = /* @__PURE__ */ (a());", SourceType::mjs());
    cases.add("x = /* @__PURE__ */ (a().b);", SourceType::mjs());
    cases.add("x = /* @__PURE__ */ (a().b)();", SourceType::mjs());
    cases.add("x = /* @__PURE__ */ a().b().c;", SourceType::mjs());
    cases.add("const a = /* #__NO_SIDE_EFFECTS__ */ (() => {});", SourceType::mjs());
    cases.add("const a = /* #__NO_SIDE_EFFECTS__ */ (function() {});", SourceType::mjs());
    cases.add("const a = (/* #__NO_SIDE_EFFECTS__ */ x => x);", SourceType::mjs());
    cases.add("export default /* #__NO_SIDE_EFFECTS__ */ function f() {}", SourceType::mjs());
    cases.add("export default /* #__NO_SIDE_EFFECTS__ */ async function f() {}", SourceType::mjs());

    cases.group("annotations_after_separators");
    cases.add("f(a, /* @__PURE__ */\n  g());", SourceType::mjs());
    cases.add("[a, /* #__NO_SIDE_EFFECTS__ */\n  () => {}];", SourceType::mjs());
    cases.add("f(a, /* @__PURE__ */\n  b);", SourceType::mjs());
    cases.add("function h(a, /* @__PURE__ */\n  b) {}", SourceType::mjs());
    cases.add("let a = 1, /* @__PURE__ */\n  b = f();", SourceType::mjs());

    cases.group("annotations_among_leading_comments");
    cases.add("// c\n/* @__PURE__ */ foo();", SourceType::mjs());
    cases.add(
        "/*#__NO_SIDE_EFFECTS__*/ /* c */ /*#__NO_SIDE_EFFECTS__*/ function foo() {}",
        SourceType::mjs(),
    );

    cases.group("comments_assigned_before_checkpoint");
    cases.add("f(a, // c\n  (b, // e\n  d));", SourceType::mjs());
    cases.add("f(a, // c\n  async (b, // e\n  d));", SourceType::mjs());

    cases.group("fatal_error");
    cases.add("foo(/* a */", SourceType::mjs());
    cases.add("f(a /* c */\n b);", SourceType::mjs());
    cases.add("if (a /* c */\n b();", SourceType::mjs());

    cases.group("list_boundaries");
    cases.add("function f() { 'use strict'; // c\n}", SourceType::mjs());
    cases.add("function f() { /* a */ x; /* b */ }", SourceType::mjs());
    cases.add("function f() { /* a */ 'use strict'; /* b */ x; /* c */ }", SourceType::mjs());
    cases.add("function f() { x; /* a */ 'not a directive'; /* b */ }", SourceType::mjs());
    cases.add("{ foo(); /* c */ }", SourceType::mjs());
    cases.add("function f() { return /* c */ (a); }", SourceType::mjs());
    cases.add("var x = /** @class */ (function () {})();", SourceType::mjs());
    cases.add("x = { a: /* v */ 1 // c\n};", SourceType::mjs());
    cases.add("x = [/* a */\u{a0}a];", SourceType::mjs());
    cases.add("x = { a: 1, // c\n};", SourceType::mjs());

    cases.group("comma_separated_lists");
    cases.add("f(\n  a, // c\n  b,\n);", SourceType::mjs());
    cases.add("x = [\n  a, // c\n  b,\n];", SourceType::mjs());
    cases.add("x = {\n  a: 1, // c\n  b: 2,\n};", SourceType::mjs());
    cases.add("function f(\n  a, // c\n  b,\n) {}", SourceType::mjs());
    cases.add("let a = 1, // c\n  b = 2;", SourceType::mjs());
    cases.add("[\n  a, // c\n  b,\n] = x;", SourceType::mjs());
    cases.add("f(\n  a, /* x */ // c\n  b,\n);", SourceType::mjs());
    cases.add("f(a, /* c */ b);", SourceType::mjs());
    cases.add("f(\n  a,\n  // c\n  b,\n);", SourceType::mjs());

    cases.group("comment_runs");
    cases.add("f(\n  a,\n  /* x */ // c\n  b,\n);", SourceType::mjs());
    cases.add("foo(); /* x */ // c\nbar();", SourceType::mjs());
    cases.add("foo();\n/* x */ // c\nbar();", SourceType::mjs());
    cases.add("foo(); /* x */ bar();", SourceType::mjs());
    cases.add("x = a /* x */ + // c\n  b;", SourceType::mjs());

    cases.group("binding_lists");
    cases.add("const {\n  a, // c\n  b,\n} = x;", SourceType::mjs());
    cases.add("const [\n  a, // c\n  b,\n] = x;", SourceType::mjs());
    cases.add("const [a, , // c\n b] = x;", SourceType::mjs());
    cases.add("function f(\n  a, /* x */ // c\n  b,\n) {}", SourceType::mjs());
    cases.add("declare function f(a: T, ...b: any[], // trailing b\n) {}", SourceType::ts());
    cases.add("const { a = b /* c */ + d } = x;", SourceType::mjs());
    cases.add("const { a /* c */ = b } = x;", SourceType::mjs());

    cases.group("elisions");
    cases.add("const [/* a */ , /* b */ , // c\n d] = x;", SourceType::mjs());
    cases.add("const [, // c\n ...b] = x;", SourceType::mjs());
    cases.add("const [a, , // c\n ] = x;", SourceType::mjs());
    cases.add("[a, , // c\n b] = x;", SourceType::mjs());
    cases.add("[/* a */ , /* b */ , // c\n d] = x;", SourceType::mjs());
    cases.add("([a, , // c\n b]) => {};", SourceType::mjs());
    cases.add("([a, , // c\n b] = y) => {};", SourceType::mjs());

    cases.group("line_comment_trailing_whitespace");
    cases.add("function f() {\n  foo(); // a \n  // b\n}", SourceType::mjs());
    cases.add("x = (\n  a // a \n  // b\n);", SourceType::mjs());

    cases.group("operators");
    cases.add("x = a + /* b */ b;\ny = c ? /* d */ d : /* e */ e;", SourceType::mjs());
    cases.add("x = a /* op */ + b;", SourceType::mjs());

    cases.group("class_elements");
    cases.add(
        "class C {\n  // a\n  a() {} // after a\n  /* b */ b = 1;\n  // end\n}",
        SourceType::mjs(),
    );
    cases.add("class C {\n  // only\n}", SourceType::mjs());

    cases.group("empty_class_elements");
    cases.add("class C {\n  a() {}\n  // before semi\n  ;\n  b() {}\n}", SourceType::mjs());
    cases.add("class C {\n  a() {};\n  // c\n  b() {}\n}", SourceType::mjs());
    cases.add("class C {\n  a() {}\n  ; /* x */ ;\n  b() {}\n}", SourceType::mjs());

    cases.group("switch_cases");
    cases.add("switch (x) {\n  // a\n  case 1:\n    foo();\n    // falls through\n  case 2: // two\n    bar();\n  // end\n}", SourceType::mjs());
    cases.add("switch (x) {\n  // only\n}", SourceType::mjs());

    cases.group("decorators_before_export");
    cases.add("// before\n@dec export class C {}", SourceType::ts());
    cases.add("foo(); // after foo\n@dec export class C {}", SourceType::ts());
    cases.add("foo();\n/** doc */\n@dec export class C {}", SourceType::ts());
    cases.add("foo();\n/** doc */\n@dec export default class C {}", SourceType::ts());
    cases.add("@a /* between */ @b export class C {}", SourceType::ts());
    cases.add("@dec(a /* c */ + b) export class C {}", SourceType::ts());
    cases.add("namespace N {\n  // before\n  @dec export class C {}\n}", SourceType::ts());

    cases.group("top_level_await_reparse");
    let line = "await /x/u; f(a, /* c */ b); // t\n";
    cases.add(&format!("{line}{line}{line}export {{}};"), SourceType::unambiguous());
    cases.add("'use strict'; // c\nawait /x/u;\nimport 'z';", SourceType::unambiguous());
    cases.add("await /x/u; y = /* @__PURE__ */ f().x; import 'z';", SourceType::unambiguous());
    cases.add("await /* @__PURE__ */ f().x; import 'z';", SourceType::unambiguous());
    cases.add("await /x/u; // t\n// l\nf(a, // c\n);\nimport 'z';", SourceType::unambiguous());
    cases.add(
        "await /x/u; /* @__NO_SIDE_EFFECTS__ */ function f() {}\n/* @__PURE__ */ g(await /x/u); import 'z';",
        SourceType::unambiguous(),
    );
    cases.add("// a\nawait /x/; // b\nf(a, // c\n);\nexport {}; // d", SourceType::unambiguous());
    cases.add(
        "// a\nawait(x); // b\nf(a, // c\n); ({ a = /* d */ 1 }); // e",
        SourceType::unambiguous(),
    );
    insta::assert_snapshot!(cases.0);
}

#[test]
fn comment_owners_of_rebuilt_nodes_are_in_ast() {
    let cases = [
        ("x = ((/* c */ a)) => 0;", SourceType::mjs()),
        ("x = ((a /* c */)) => 0;", SourceType::mjs()),
        ("(/* c */ [a]) = b;", SourceType::mjs()),
        ("({ a } /* c */) = b;", SourceType::mjs()),
        ("x = ((/* c */ [a])) = b;", SourceType::mjs()),
        ("for ((/* c */ { a }) in b);", SourceType::mjs()),
        ("for (([a] /* c */) of b);", SourceType::mjs()),
        ("++(/* c */ (a.b));", SourceType::mjs()),
        ("((a.b) /* c */)--;", SourceType::mjs()),
        ("(/* c */ (a)) = b;", SourceType::mjs()),
        ("class C { #p; m() { ((/* c */ (this.#p as number))) = 1; } }", SourceType::ts()),
        ("interface I extends a + /* c */ b {}", SourceType::ts()),
        ("interface I extends (/* c */ a) {}", SourceType::ts()),
        ("interface I extends f(a /* c */, /* @__PURE__ */ g()) {}", SourceType::ts()),
        ("interface I extends a, /* @__PURE__ */ f() {}", SourceType::ts()),
        ("interface I { [a: string, b: Foo<A /* c */, B>]: T }", SourceType::ts()),
        ("type T = infer X /* c1 */ extends /* c2 */ A /* c3 */ ? B : C;", SourceType::ts()),
        ("([a /* c */, b]) => {};", SourceType::mjs()),
        ("({ a: /* c */ b }) => {};", SourceType::mjs()),
        ("({ a /* c */ }) => {};", SourceType::mjs()),
        ("([a /* c */]: T) => {};", SourceType::ts()),
        ("(async /* c */: T) => {};", SourceType::ts()),
        ("(this /* c */) => {};", SourceType::mjs()),
        ("(...[a /* c */]) => {};", SourceType::mjs()),
        ("({ a = /* c */ 1 }) => {};", SourceType::mjs()),
        ("class C extends A, B</* c */ T> {}", SourceType::ts()),
        ("class C extends A extends B</* c */ T> {}", SourceType::ts()),
        ("class C implements I</* c */ A> extends B {}", SourceType::ts()),
        ("class C { @dec(/* c */ a) static {} }", SourceType::ts()),
        ("class C { @dec(/* c */ a) [k: string]: number }", SourceType::ts()),
        ("@dec(/* c */ a) export default interface I {}", SourceType::ts()),
        ("@dec(/* c */ a) export default function f() {}", SourceType::ts()),
        ("@dec(/* c */ a) export default async function f() {}", SourceType::ts()),
        ("@dec(/* c */ a) let x = 1;", SourceType::ts()),
        ("interface I implements A</* c */ B> {}", SourceType::ts()),
        ("const { ...a: /* c */ b } = {};", SourceType::ts()),
        ("type T = import(/* c */ A);", SourceType::ts()),
        ("type T = import('a', { .../* c */ x });", SourceType::ts()),
        ("type T = import('a', { [/* c */ k]: v });", SourceType::ts()),
        ("type T = [/* c */ A?];", SourceType::ts()),
    ];
    let mut missing = Vec::new();
    for (source, source_type) in cases {
        for preserve_parens in [true, false] {
            let allocator = Allocator::default();
            let options = ParseOptions { preserve_parens, ..ParseOptions::default() };
            let parsed =
                Source::from_str(source, source_type, &allocator).parse_with_options(options);
            let mut nodes = Nodes::default();
            nodes.visit_program(&parsed.program);
            for comment in &parsed.program.comments {
                if comment.node_id.get().is_none_or(|id| !nodes.0.contains_key(&id)) {
                    let comment = comment.span.source_text(source);
                    missing
                        .push(format!("{source} (preserve_parens: {preserve_parens}): {comment}"));
                }
            }
        }
    }
    assert!(missing.is_empty(), "Comment owners are not in the AST:\n{}", missing.join("\n"));
}
