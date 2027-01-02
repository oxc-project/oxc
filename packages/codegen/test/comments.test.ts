import { parseSync, Visitor } from "oxc-parser";
import { describe, expect, test } from "vitest";

import { printSync } from "../dist/index.js";
import { checkFixture } from "./utils/common.ts";

describe("comment conformance", () => {
  test("preserves mappings and return arguments across comment chunks", () => {
    const source = `log("${"a".repeat(16384)}");
log("${"b".repeat(256)}");
// text sliced from a two-byte source
function f() { return (// keep this expression 🦊
  x + y); }
/* another long comment */ f();`;
    expect(checkFixture("test.js", source, "js", "module", undefined, true)).toBe(true);
  });

  test.each([
    "const a = [\n// first\n1,\n// second\n2,\n// third\n3\n]",
    "// lead\nexport default /* x */ function foo() { /* body */ }",
    "import(/* @vite-ignore */ url)",
    'import(/* webpackChunkName: "x" */ "./x")',
    "/**\n * Some docs\n * @returns number\n */\nfunction f() { /*hello*/ return 1; }",
    "const v = (/* @__PURE__ */ foo()).bar()",
    "const { /* empty */ } = obj;",
    "const [ /* empty */ ] = xs;",
    'export * /* a */ as /* b */ ns /* c */ from "m";',
    'import /* a */ x /* b */, /* c */ * /* d */ as /* e */ ns /* f */ from "m";',
    "condition ?\n  /* v8 ignore next */ uncovered() :\n  coveredAlternate();",
    "// only",
    "/* only */",
    "// top\nconst x = /* a */ foo(1, /* b */ 2); // end\n// eof",
    "/* hi */ x(); /* there */ y(); /* last */",
    "// lead\n'use strict'; // tail\nfoo();",
    "const x = [/* a */]; const y = {/* b */}; f(/* c */);",
    "function f(/* hi */ x, /* there */ y /* y */) { /* a */ }",
    "function f(/* hi */) { /* a */ }",
    "const a = [1, // xx\n 2, /* zz */ 3];",
    "const a = [/* first */, 1, /* second */, 2, /* third */, 3, /* tail */];",
    "foo( /* hi */ a /* a */, b // b\n);",
    "let obj = { /* p */ a: 1, // t\n b: /* v */ 2 };",
    "/* #__PURE__ */ foo(); const x = /* @__PURE__ */ new A();",
    "/*#__NO_SIDE_EFFECTS__*/function f() {}",
    "{ /* @__PURE__ */ (function() {})(); }",
    "const x = /* before */ /*#__PURE__*/ /* after */ f();",
    "const x =\r\n /* one */\u2028 /* two */\n f();",
    "class C { /* foo */ x = 1; // y\n m() { /* inner */ } }",
    "({ async * // hi\n[key]() {} });",
    "({ async *\n/* hi */\n[key]() {} });",
    "({ async /* a */ /*! b */ foo() {} });",
    "class C { static\n/* hi */\nasync foo() {} }",
    "class C { async /* a */ /*! b */ foo() {} }",
    "function f() { return /* skip */; }",
    'import { /* hi */ x, y } from "foo";',
    "let x = a /* first */ + /* second */ b;",
    "function f() {return (// ok\n x);}",
    "function f() {throw (// ok\n x);}",
    "/* istanbul ignore file */\n// foo\nlet a;",
    "const { x /* keep */ } = obj;",
    "switch (x) { case 1: a(); b(); // fall through\ndefault: c(); // last\n}",
    "const x = foo.bar /* c */.baz;",
    "/* annotated */\nexport function f() { /* body */ }",
    "function f(){return (// left\nx) + y;}",
    "function f(){return (// #__NO_SIDE_EFFECTS__\nfunction() {})();}",
    'function f(){return (// #__KEY__\n"x") + 1;}',
    "function* f(){yield /* a */ * // b\ny;}",
    "function* f(){yield* (// before\nx, y);}",
    "throw (// #__PURE__\n/* inner */ foo());",
    "function f() {return (// #__NOINLINE__\ng());}",
    "const fn=()=>/* @__NOINLINE__ */({method(){}}).method();",
    "use(/* #__NOINLINE__ */ ((f())));",
    "a / /* a */ (// b\nb + c);",
    "a = (b + c /* inner */) /* outer */ * d;",
    "(x += y // keep\n) * z;",
    "(a, b // callee\n)?.();",
    "f((a, b /* first */), c);",
    "[a,(/* before */b,c/* after */),d];",
    "x = a ? b : // c1\n(/* c2 */ d);",
    "x = { a: /* c */ /*! L */ b, c };",
    "x = `a${( // c\nb)}c`;",
    "function f(){return (// #__NO_SIDE_EFFECTS__\n() => x)();}",
    "function f() { return (// before\nfn /* after */)(); }",
    "(/* before */ {x} = obj) /* after */;",
    "const f = () => ((1 /* inner */) /* outer */);",
  ])("JavaScript %s", (source) => {
    expect(checkFixture("test.js", source, "js", "module", undefined, true)).toBe(true);
  });

  test.each([
    "interface X { /** a */ a: number; // t\n b: /* x */ string; }",
    "const f = (/* param */ p: string) => /* body */ p;",
    "const f = function(/*one*/ ...x: string[]) { };",
    "class C { async * /* a\nb */ [k]() {} }",
    "class C { static /* a\nb */ readonly [k: string]: number; }",
    'enum E { [/* c */ "C" /* d */] = 3 }',
    "type M = { readonly /* bracket */ [/* key */ K in T]: V };",
    "interface I { readonly /* index */ [k: string]: T; [Q.x] // key\n?: T; }",
    "type T = [A,\n/* keep */\n];",
    "enum E { A,\n// keep\n}",
    "type A = T[/* array */];",
    "const el = <>{/* c */}<X /></>;",
    'const x = <a /* title */ b="x">{/* jsx */}</a>;',
    "<Foo // name\n id={x} /* last */ />;",
    "<Foo a /* key */= /* value */ {x /* end */} />;",
    "console.log(<div {/*before*/ ...x} />)",
    "const x = (/* keep */ value) satisfies T;",
    "const x = (value as T /* after */).prop;",
    "(/* target */ x as number) = y;",
    "type T = A | /* a */ ((// b\nB) & C);",
    "type T = keyof /* keys */ (A | B);",
    "type T = X extends /* before */ (infer Y extends Z) /* after */ ? Y : never;",
    "function f(x\n// input\n: number) /* result */: void {}",
    "function f<T, // first\n/* second */>() {}",
    "interface I { foo? /* end */; }",
    "<A>{(/* before */ a, b /* after */)}</A>;",
    "<A {...(/* props */ a, b)}>{...(c, d /* children */)}</A>;",
    "const x = (x /* hi\n */) as T;",
    "const x = ((f()) // hi\n) satisfies T;",
    "const x = (value /* keep\n */)!;",
    "const x = (/* keep */ f)<T>;",
  ])("TSX %s", (source) => {
    expect(checkFixture("test.tsx", source, "tsx", "module", undefined, true)).toBe(true);
  });
});

test.each([false, true])(
  "keeps comments in parameter lists after remapping identifiers (rawTransfer=%s)",
  (rawTransfer) => {
    const sourceText =
      "export interface I { foo(/** @deprecated */): void; }\nexport declare function f(// keep\n): void;";
    const sourceFilename = "input.d.ts";
    const { program } = parseSync(sourceFilename, sourceText, {
      experimentalComments: true,
      rawTransfer,
    });
    const expected =
      "export interface I {\n\tfoo(/** @deprecated */): void;\n}\nexport declare function f(\n// keep\n): void;\n";
    expect(printSync(program, { ts: true }).code).toBe(expected);

    new Visitor({
      Identifier(node) {
        node.start = sourceText.length - 1;
        node.end = sourceText.length;
      },
    }).visit(program);

    expect(printSync(program, { ts: true }).code).toBe(expected);
    expect(printSync(program, { ts: true, sourcemap: true, sourceFilename, sourceText }).code).toBe(
      expected,
    );
  },
);

test.each([
  [
    "export declare /* keep */ function f(/* params */): void;",
    "export declare function f(/* keep */ /* params */): void;",
  ],
  [
    "interface I { [Q.x] // key\n?(): T; foo? /* end */; }",
    "interface I {\n\t[Q.x]?(\n\t// key\n\t): T;\n\tfoo? /* end */;\n}",
  ],
  [
    "type M = { readonly /* bracket */ [/* key */ K in T]: V; /* end */ };",
    "type M = { readonly /* bracket */ /* end */ [/* key */ K in T]: V };",
  ],
  [
    'export declare /* keep */ module "n" with {\n  /* attributes */\n} {}',
    'export declare module "n" with {\n\t/* keep */\n\t/* attributes */\n} {}',
  ],
])("prints comments from merged ESTree owners consistently in %s", (sourceText, expected) => {
  const sourceFilename = "input.ts";
  const { program } = parseSync(sourceFilename, sourceText, { experimentalComments: true });
  expect(printSync(program, { ts: true }).code).toBe(expected + "\n");
  expect(printSync(program, { ts: true, sourcemap: true, sourceFilename, sourceText }).code).toBe(
    expected + "\n",
  );
});

test("prints HTML line comments as ordinary line comments", () => {
  const sourceText = "<!-- open\nx();\n--> close\n";
  const { program } = parseSync("input.js", sourceText, {
    sourceType: "script",
    experimentalComments: true,
  });
  expect(printSync(program).code).toBe("// open\nx();\n// close\n");
});

test.each(["break", "continue"])("keeps the label on a commented %s", (keyword) => {
  const sourceText = `outer: for (;;) { for (;;) { ${keyword} /* a */ /*! b */ outer; } }`;
  const { program } = parseSync("input.js", sourceText, { experimentalComments: true });
  const { code } = printSync(program);
  expect(code).toContain(`${keyword} /* a */ /*! b */ outer;`);
});

test.each([false, true])(
  "keeps line comments inside restricted expressions (preserveParens=%s)",
  (preserveParens) => {
    for (const source of [
      "function f(){return (// #__NO_SIDE_EFFECTS__\nfunction() {})();}",
      "function f(){return (// left\nx) + y;}",
      "function f(){throw (// target\nx) = y;}",
      "function* f(){yield (// left\nx) + y;}",
    ]) {
      const { program } = parseSync("input.js", source, {
        experimentalComments: true,
        preserveParens,
      });
      const { code } = printSync(program);
      const { program: reparsed, errors, comments } = parseSync("input.js", code);
      expect(errors).toEqual([]);
      expect(comments).toHaveLength(1);
      const fn = reparsed.body[0];
      expect(fn.type === "FunctionDeclaration" && fn.body?.body).toHaveLength(1);
    }
  },
);

test.each([false, true])(
  "moves comments with a statement and leaves the AST reusable (rawTransfer=%s)",
  (rawTransfer) => {
    const { program } = parseSync("input.js", "// first\na();\n// second\nb();", {
      experimentalComments: true,
      rawTransfer,
    });
    program.body.reverse();
    expect(printSync(program).code).toBe("// second\nb();\n// first\na();\n");
    expect(printSync(program.body[0]).code).toBe("// second\nb();\n");
    expect(printSync(program).code).toBe("// second\nb();\n// first\na();\n");
  },
);

test.each([false, true])(
  "keeps comments on flattened ESTree owners (preserveParens=%s)",
  (preserveParens) => {
    const source =
      "const [/* first */, /* second */, .../* rest */ tail] = xs; function f(/* args */) {}";
    const { program } = parseSync("input.js", source, {
      experimentalComments: true,
      preserveParens,
    });
    const { code } = printSync(program);
    const { program: reparsed, errors, comments } = parseSync("input.js", code);
    expect(errors).toEqual([]);
    expect(comments.map((comment) => comment.value.trim()).sort()).toEqual([
      "args",
      "first",
      "rest",
      "second",
    ]);
    expect(reparsed.body[0]).toMatchObject({
      type: "VariableDeclaration",
      declarations: [
        { id: { type: "ArrayPattern", elements: [null, null, { type: "RestElement" }] } },
      ],
    });
  },
);

test.each([
  { ts: false, sourcemap: false },
  { ts: true, sourcemap: false },
  { ts: false, sourcemap: true },
  { ts: true, sourcemap: true },
])("selects comment support once per print (ts=$ts, sourcemap=$sourcemap)", ({ ts, sourcemap }) => {
  const filename = ts ? "input.ts" : "input.js";
  const sourceText = ts ? "const x: number = /* keep */ a + b;" : "const x = /* keep */ a + b;";
  const options = { ts, sourcemap, sourceText };
  const { program } = parseSync(filename, sourceText, { experimentalComments: true });
  const plain = parseSync(filename, sourceText).program;

  expect(program.comment).toBeNull();
  expect(printSync(program, options).code).toContain("/* keep */");
  expect(printSync(program, { ...options, comments: false })).toEqual(printSync(plain, options));
  expect(printSync(program, options).code).toContain("/* keep */");

  Object.defineProperty(plain.body[0], "comment", {
    get() {
      throw new Error("read comment metadata in a plain printer");
    },
  });
  expect(printSync(plain, options).code).toContain("a + b;");
});

test("prints nested comments with an explicit opt-in when a new root omits metadata", () => {
  const { program } = parseSync("input.js", "const a = [/* one */ 1, 2, 3];", {
    experimentalComments: true,
  });
  delete program.comment;
  expect(printSync(program).code).toBe("const a = [\n\t1,\n\t2,\n\t3\n];\n");
  expect(printSync(program, { comments: true }).code).toBe(
    "const a = [\n\t/* one */ 1,\n\t2,\n\t3\n];\n",
  );
});

test.each([false, true])(
  "uses attached layout without reading sourceText (rawTransfer=%s)",
  (rawTransfer) => {
    const { program } = parseSync("input.js", "const x =\n  /* before */\n  /*#__PURE__*/ f();", {
      experimentalComments: true,
      rawTransfer,
    });
    const expected = "const x = \n/* before */\n/*#__PURE__*/ f();\n";
    expect(printSync(program).code).toBe(expected);
    expect(
      printSync(program, {
        get sourceText(): string {
          throw new Error("unexpected source text read");
        },
      }).code,
    ).toBe(expected);
  },
);

test("keeps the line break before a legal notice when its text changes", () => {
  const { program } = parseSync("input.js", "/* first */ /*! license */ f();", {
    experimentalComments: true,
  });
  program.body[0].comment!.leading[1].value = " updated ";
  expect(printSync(program).code).toBe("/* first */\n/* updated */ f();\n");
});

test("prints attached groups without inspecting unrelated properties", () => {
  const { program } = parseSync("input.js", "use(/* before */ /*#__PURE__*/ f());", {
    experimentalComments: true,
  });
  Object.defineProperty(program.body[0], "metadata", {
    enumerable: true,
    get() {
      throw new Error("unexpected metadata read");
    },
  });
  expect(printSync(program).code).toBe("use(\n\t/* before */\n\t/*#__PURE__*/ f()\n);\n");
});

test.each([
  [
    "export default /* before */ /*#__PURE__*/ f();",
    "export default /* before */ /*#__PURE__*/ f();",
  ],
  ["const a = (x) /* keep */ .y;", "const a = x /* keep */.y;"],
  ["const a = { x: (/* keep */ x) };", "const a = { x: /* keep */ x };"],
  ["((x => x) /* keep */)(1);", "((x) => x) /* keep */(1);"],
  [
    "({a: /* left */ b = 1, d /* right */ = 3} = x);",
    "({a: /* left */ b = 1, d /* right */ = 3} = x);",
  ],
  [
    "namespace A./* B */ B /* block */ {} enum E /* body */ {}",
    "namespace A./* B */ B /* block */ {}\nenum E /* body */ {}",
  ],
  ["interface I /* a */ {} enum E { /* b */ }", "interface I /* a */ {}\nenum E {\n\t/* b */\n}"],
  ["const x = (/*a*/ (x + y) /*b*/) + z;", "const x = (/*a*/ x + y /*b*/) + z;"],
])("keeps comments in place when printing %s", (source, expected) => {
  const { program } = parseSync("input.ts", source, { experimentalComments: true });
  expect(printSync(program, { ts: true }).code).toBe(expected + "\n");
});

test("keeps comments on the left operand of a private-in check without parentheses", () => {
  const { program } = parseSync(
    "input.js",
    "class X { #x; check(o) { return (/* a */ #x in o /* b */) && true; } }",
    {
      experimentalComments: true,
      preserveParens: false,
    },
  );
  expect(printSync(program).code).toContain("return (/* a */ #x in o /* b */) && true;");
});

test("prints a long left-associative chain with commented parentheses", () => {
  const depth = 3000;
  const tail = ") /*keep*/ + x".repeat(depth);
  const { program } = parseSync("input.js", "(".repeat(depth) + "x" + tail + ";", {
    experimentalComments: true,
    rawTransfer: false,
  });
  expect(printSync(program).code).toBe("x" + " /*keep*/ + x".repeat(depth) + ";\n");
});

test("preserves an inline annotation introduced midway through a plain argument list", () => {
  const { program } = parseSync("input.js", "use(a, b, f());");
  const statement = program.body[0];
  if (statement.type !== "ExpressionStatement" || statement.expression.type !== "CallExpression") {
    throw new Error("Expected a call");
  }
  statement.expression.arguments[1].comment = {
    leading: [],
    trailing: [
      {
        type: "Block",
        value: " @__NOINLINE__ ",
        start: 8,
        end: 27,
        precededByNewline: false,
        followedByNewline: false,
        isLegal: false,
      },
    ],
    dangling: [],
  };
  expect(printSync(program, { comments: true }).code).toBe("use(a, b, /* @__NOINLINE__ */ f());\n");
});

test("keeps the first attached comment on a nested binary operand", () => {
  const { program } = parseSync("input.js", "a + b;");
  const statement = program.body[0];
  if (
    statement.type !== "ExpressionStatement"
    || statement.expression.type !== "BinaryExpression"
  ) {
    throw new Error("Expected a binary expression");
  }
  statement.expression.right.comment = {
    leading: [
      {
        type: "Block",
        value: " keep ",
        start: 4,
        end: 14,
        precededByNewline: false,
        followedByNewline: false,
        isLegal: false,
      },
    ],
    trailing: [],
    dangling: [],
  };
  expect(printSync(program, { comments: true }).code).toBe("a + /* keep */ b;\n");
});
