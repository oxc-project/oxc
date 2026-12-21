import { Worker } from "node:worker_threads";
import { runInNewContext } from "node:vm";
import { describe, expect, it } from "vitest";

import { minify, minifySync } from "../index";
import type { CodegenOptions } from "../index";

describe("simple", () => {
  const code = "/*! legal comment */\nfunction foo() { var bar; bar(undefined) } foo();";

  it("matches output", () => {
    const ret = minifySync("test.js", code, { sourcemap: true });
    expect(ret.code).toEqual("function foo(){var e;e(void 0)}foo();");
    expect(ret.errors.length).toBe(0);
    expect(ret.map).toMatchObject({
      names: ["bar"],
      sources: ["test.js"],
      sourcesContent: [code],
      version: 3,
    });
  });

  it("adds scope information with `sourcemap.scopes`", () => {
    const ret = minifySync("test.js", code, { sourcemap: { scopes: true } });
    expect(ret.code).toEqual("function foo(){var e;e(void 0)}foo();");
    expect(ret.map?.scopes).toHaveLength(1);
    expect(ret.map?.ranges).toHaveLength(1);
    // The mangled name is the binding expression of `bar`.
    expect(ret.map?.names).toEqual(expect.arrayContaining(["bar", "e", "foo", "Function"]));

    const withoutScopes = minifySync("test.js", code, { sourcemap: true });
    expect(withoutScopes.map?.scopes).toBeUndefined();
    expect(withoutScopes.map?.ranges).toBeUndefined();
  });

  it("can turn off everything", () => {
    const ret = minifySync("test.js", code, {
      compress: false,
      mangle: false,
      codegen: { removeWhitespace: false },
    });
    expect(ret.code).toBe("function foo() {\n\tvar bar;\n\tbar(undefined);\n}\nfoo();\n");
  });

  it.each([
    [true, undefined, "export let caf\\u00E9=`na\\u00EFve \\u2615`;"],
    [true, true, "export let caf\\u00E9=`na\\u00EFve \\u2615`;"],
    [true, false, 'export let caf\\u00E9 = "na\\u00EFve \\u2615";\n'],
    [false, true, "export let café=`naïve ☕`;"],
    [false, false, 'export let café = "naïve ☕";\n'],
    [undefined, true, "export let café=`naïve ☕`;"],
    [undefined, false, 'export let café = "naïve ☕";\n'],
  ] as const)(
    "codegen.asciiOnly=%s, removeWhitespace=%s",
    (asciiOnly, removeWhitespace, expected) => {
      const ret = minifySync("test.js", "export let café = 'naïve ☕';", {
        codegen: { asciiOnly, removeWhitespace },
      });
      expect(ret.code).toBe(expected);
      expect(ret.errors.length).toBe(0);
    },
  );

  it("preserves Unicode legal comments with codegen.asciiOnly", () => {
    const ret = minifySync("test.js", "/*! café 😀 */\nexport let x = 'é';", {
      codegen: { asciiOnly: true, legalComments: "inline" },
    });
    expect(ret.code).toBe("/*! café 😀 */\nexport let x=`\\u00E9`;");
    expect(ret.errors.length).toBe(0);
  });

  it("rejects empty legalComments.linked path", () => {
    const ret = minifySync("test.js", "foo();", { codegen: { legalComments: { linked: "" } } });
    expect(ret.errors.length).toBe(1);
    expect(ret.errors[0].message).toContain("legalComments.linked must be a non-empty path");
    expect(ret.errors[0].codeframe).toBeNull();
  });

  it("defaults to esnext", () => {
    const code = "try { foo } catch (e) {}";
    const ret = minifySync("test.js", code);
    expect(ret.code).toBe("try{foo}catch{}");
  });

  it("returns parser error", () => {
    const code = "const";
    const ret = minifySync("test.js", code);
    expect(ret.code).toBe("");
    expect(ret.errors.length).toBe(1);
  });

  it("supports drop_labels option", () => {
    const code = "PURE: { foo(); bar(); } OTHER: for (;;) for (;;) break OTHER;";
    const ret = minifySync("test.js", code, {
      compress: { dropLabels: ["PURE"] },
      mangle: false,
    });
    expect(ret.code).toBe("OTHER:for(;;)for(;;)break OTHER;");
    expect(ret.errors.length).toBe(0);
  });
});

it.each([
  ["test.js", false],
  ["test.js", true],
  ["test.cjs", false],
  ["test.cjs", true],
] as const)("preserves Annex B aliases with unused: false (%s, mangle: %s)", (filename, mangle) => {
  const source = `
    var r = {};
    function main() {
      var f;
      {
        function f() { return 1; }
        r.f = f;
      }
      return f();
    }
    main();
  `;
  const ret = minifySync(filename, source, { compress: { unused: false }, mangle });
  expect(ret.errors).toEqual([]);
  expect(runInNewContext(ret.code)).toBe(1);
});

describe("module option", () => {
  it("parses as a script with module: false when the filename has no JS extension", () => {
    const source = `(function () {
  var log = [], bank = { kind: "bank" }, click;
  if (bank) { function draw() { log.push("draw " + bank.kind); } click = function () { draw(); }; }
  var imgs = { kind: "imgs" };
  if (imgs) { function set(v) { log.push("set " + v); } set(imgs.kind); }
  click();
  result = log.join(", ");
})();`;
    const ret = minifySync("page.html inline <script>", source, { module: false });
    expect(ret.errors).toEqual([]);
    const context: { result?: string } = {};
    runInNewContext(ret.code, context);
    expect(context.result).toBe("set imgs, draw bank");
  });

  it("keeps TypeScript from the filename with module: false", () => {
    const ret = minifySync("test.ts", "let x: number = 1; console.log(x);", { module: false });
    expect(ret.errors).toEqual([]);
    expect(ret.code).toBe("let x:number=1;console.log(1);");
  });
});

describe("codegen comments", () => {
  const source = `
    // regular comment
    /*! legal comment */
    /** JSDoc comment */
    export function documented(value) { return value; }
    export const a = /* @__PURE__ */ make();
    export const b = /* #__PURE__ -- @preserve */ make();
    export const c = /* #__PURE__ */ new Thing();
    /* @__NO_SIDE_EFFECTS__ */
    export function factory(value) { return value; }
    /* #__PURE__ -- unused call */ unused();
  `;

  it.each([
    [undefined, false, false],
    [false, false, false],
    [true, true, true],
    [{}, false, false],
    [{ annotation: true }, true, false],
    [{ jsdoc: true }, false, true],
    [{ annotation: true, jsdoc: true }, true, true],
  ] satisfies [CodegenOptions["comments"], boolean, boolean][])(
    "comments=%j preserves annotations=%s, jsdoc=%s",
    (comments, annotation, jsdoc) => {
      const result = minifySync("test.mjs", source, { codegen: { comments } });

      expect(result.errors).toHaveLength(0);
      for (const comment of [
        "/* @__PURE__ */",
        "/* #__PURE__ -- @preserve */",
        "/* #__PURE__ */",
        "/* @__NO_SIDE_EFFECTS__ */",
      ]) {
        expect(result.code.includes(comment)).toBe(annotation);
      }
      expect(result.code.includes("/** JSDoc comment */")).toBe(jsdoc);
      expect(result.code).not.toContain("regular comment");
      expect(result.code).not.toContain("legal comment");
      expect(result.code).not.toContain("unused");
      expect(result.code).not.toContain("value");
    },
  );

  it.each([true, false])("preserves annotations with removeWhitespace=%s", (removeWhitespace) => {
    const result = minifySync("test.mjs", "export const a = /* @__PURE__ */ make();", {
      compress: false,
      mangle: false,
      codegen: { comments: { annotation: true }, removeWhitespace },
    });

    expect(result.errors).toHaveLength(0);
    expect(result.code).toBe(
      removeWhitespace
        ? "export const a=/* @__PURE__ */ make();"
        : "export const a = /* @__PURE__ */ make();\n",
    );
  });

  it.each([true, false])("handles legal comments separately with comments=%s", (comments) => {
    const result = minifySync("test.mjs", source, {
      codegen: { comments, legalComments: "external" },
    });

    expect(result.errors).toHaveLength(0);
    expect(result.legalComments).toEqual(["/*! legal comment */"]);
    expect(result.code).not.toContain("legal comment");
    expect(result.code.includes("/* #__PURE__ -- @preserve */")).toBe(comments);
  });

  it("preserves bundler annotations", () => {
    const result = minifySync(
      "test.mjs",
      'export const load = () => import(/* webpackChunkName: "chunk" */ /* @vite-ignore */ "chunk");',
      { codegen: { comments: { annotation: true } } },
    );

    expect(result.errors).toHaveLength(0);
    expect(result.code).toContain('/* webpackChunkName: "chunk" */');
    expect(result.code).toContain("/* @vite-ignore */");
  });

  it("produces the same result through the async API", async () => {
    const options = { codegen: { comments: true } };
    const syncResult = minifySync("test.mjs", source, options);
    const asyncResult = await minify("test.mjs", source, options);

    expect(asyncResult).toEqual(syncResult);
  });
});

describe("treeshake options", () => {
  it("respects annotations by default", () => {
    const code = "/* @__PURE__ */ foo(); bar();";
    const ret = minifySync("test.js", code, {
      compress: {},
    });
    // The @__PURE__ annotated call should be removed
    expect(ret.code).toBe("bar();");
    expect(ret.errors.length).toBe(0);
  });

  it("can disable annotations", () => {
    const code = "/* @__PURE__ */ foo(); bar();";
    const ret = minifySync("test.js", code, {
      compress: {
        treeshake: {
          annotations: false,
        },
      },
    });
    // With annotations disabled, @__PURE__ is not respected
    expect(ret.code).toBe("foo(),bar();");
    expect(ret.errors.length).toBe(0);
  });

  it("supports manual pure functions", () => {
    const code = "foo(); bar(); baz();";
    const ret = minifySync("test.js", code, {
      compress: {
        treeshake: {
          manualPureFunctions: ["foo", "baz"],
        },
      },
    });
    // foo and baz should be removed as they're marked as pure, bar should remain
    expect(ret.code).toBe("bar();");
    expect(ret.errors.length).toBe(0);
  });

  it("supports propertyReadSideEffects as boolean", () => {
    const code = "const x = obj.prop; foo();";
    const ret = minifySync("test.js", code, {
      compress: {
        treeshake: {
          propertyReadSideEffects: false,
        },
      },
    });
    expect(ret.errors.length).toBe(0);
  });

  it('supports propertyReadSideEffects as "always"', () => {
    const code = "const x = obj.prop; foo();";
    const ret = minifySync("test.js", code, {
      compress: {
        treeshake: {
          propertyReadSideEffects: "always",
        },
      },
    });
    expect(ret.errors.length).toBe(0);
  });

  it("rejects invalid propertyReadSideEffects string value", () => {
    const code = "const x = obj.prop; foo();";
    const ret = minifySync("test.js", code, {
      compress: {
        treeshake: {
          propertyReadSideEffects: "invalid" as any,
        },
      },
    });
    expect(ret.errors.length).toBe(1);
    expect(ret.errors[0].message).toContain("Invalid propertyReadSideEffects value");
    expect(ret.errors[0].codeframe).toBeNull();
  });
});

describe("async minify", () => {
  const code = "/*! legal comment */\nfunction foo() { var bar; bar(undefined) } foo();";

  it("produces same result as sync", async () => {
    const syncResult = minifySync("test.js", code, { sourcemap: true });
    const asyncResult = await minify("test.js", code, { sourcemap: true });

    expect(asyncResult.code).toEqual(syncResult.code);
    expect(asyncResult.errors.length).toBe(syncResult.errors.length);
    expect(asyncResult.map).toMatchObject(syncResult.map!);
  });
});

describe("identifier mangling", () => {
  it("mangles class private members", () => {
    const ret = minifySync(
      "test.js",
      "class Foo { #privateField = 1; method() { return this.#privateField; } }",
      { compress: false, mangle: true },
    );

    expect(ret.errors).toHaveLength(0);
    expect(ret.code).toBe("class Foo{#e=1;method(){return this.#e}}");
  });
});

describe("property mangling", () => {
  it("is independent from identifier mangling and returns a reusable cache", () => {
    const ret = minifySync("test.js", "let local; obj._often; obj._rare; obj._often;", {
      compress: false,
      mangle: false,
      mangleProps: { include: /^_/ },
    });

    expect(ret.errors).toHaveLength(0);
    expect(ret.code).toBe("let local;obj.e;obj.t;obj.e;");
    expect(ret.mangleCache).toEqual({ _often: "e", _rare: "t" });
  });

  it("keeps quoted occurrences unless quoted is enabled", () => {
    const source = "obj._field; obj['_field'];";
    expect(
      minifySync("test.js", source, {
        compress: false,
        mangle: false,
        mangleProps: { include: /^_/ },
      }).code,
    ).toBe("obj.e;obj[`_field`];");
    expect(
      minifySync("test.js", source, {
        compress: false,
        mangle: false,
        mangleProps: { include: /^_/, quoted: true },
      }).code,
    ).toBe("obj.e;obj.e;");
  });

  it("honors false entries and duplicate custom targets", () => {
    const ret = minifySync("test.js", "obj._first; obj._second; obj._keep;", {
      compress: false,
      mangle: false,
      mangleProps: {
        include: /^_/,
        cache: { _first: "A", _second: "A", _keep: false },
      },
    });

    expect(ret.code).toBe("obj.A;obj.A;obj._keep;");
    expect(ret.mangleCache).toEqual({ _first: "A", _second: "A", _keep: false });
  });

  it("keeps cache keys out of automatic targets across round trips", () => {
    const first = minifySync("test.js", "obj.foo;", {
      compress: false,
      mangle: false,
      mangleProps: { include: /./, cache: { e: false } },
    });
    expect(first.code).toBe("obj.t;");
    expect(first.mangleCache).toEqual({ e: false, foo: "t" });

    const second = minifySync("test.js", "obj.e; obj.foo;", {
      compress: false,
      mangle: false,
      mangleProps: { include: /./, cache: first.mangleCache },
    });
    expect(second.code).toBe("obj.e;obj.t;");
    expect(second.mangleCache).toEqual(first.mangleCache);
  });

  it("keeps every property readable in debug mode", () => {
    const ret = minifySync("test.js", "obj._alpha; obj._beta; obj._gamma;", {
      compress: false,
      mangle: false,
      mangleProps: { include: /^_/, debug: true },
    });
    expect(ret.code).toBe("obj._$_alpha$_;obj._$_beta$_;obj._$_gamma$_;");
  });

  it("honors exclude and reserved names", () => {
    const ret = minifySync("test.js", "obj._skipOne; obj._reserved; obj._mangle;", {
      compress: false,
      mangle: false,
      mangleProps: {
        include: /^_/,
        exclude: /^_skip(?:One|Two)$/,
        reserved: ["_reserved"],
      },
    });
    expect(ret.errors).toHaveLength(0);
    expect(ret.code).toBe("obj._skipOne;obj._reserved;obj.e;");
  });

  it("preserves the case-insensitive RegExp flag", () => {
    const ret = minifySync("test.js", "obj._FIELD; obj._other;", {
      compress: false,
      mangle: false,
      mangleProps: { include: /^_field$/i },
    });
    expect(ret.errors).toHaveLength(0);
    expect(ret.code).toBe("obj.e;obj._other;");
  });

  it("works through the async API", async () => {
    const ret = await minify("test.js", "obj._field; obj._field;", {
      compress: false,
      mangle: false,
      mangleProps: { include: /^_/ },
    });
    expect(ret.errors).toHaveLength(0);
    expect(ret.code).toBe("obj.e;obj.e;");
    expect(ret.mangleCache).toEqual({ _field: "e" });
  });

  it("does not mangle properties when parsing has errors", () => {
    const ret = minifySync("test.js", "const invalid; obj._field;", {
      compress: false,
      mangle: false,
      mangleProps: { include: /^_/ },
    });
    expect(ret.errors).toHaveLength(1);
    expect(ret.code).toBe("const invalid;obj._field;");
    expect(ret.mangleCache).toBeUndefined();
  });

  it("returns cache entries in stable lexical order", () => {
    const ret = minifySync(
      "test.js",
      "obj._zeta; obj._alpha; obj._middle; obj._beta; obj._omega;",
      {
        compress: false,
        mangle: false,
        mangleProps: { include: /^_/ },
      },
    );
    expect(Object.keys(ret.mangleCache!)).toEqual([
      "_alpha",
      "_beta",
      "_middle",
      "_omega",
      "_zeta",
    ]);
  });

  it("accepts RegExps from another realm", () => {
    const { include, exclude } = runInNewContext(
      "({ include: /^_field/i, exclude: /^_fieldKeep$/ })",
    );
    expect(include).not.toBeInstanceOf(RegExp);
    const ret = minifySync("test.js", "obj._FIELD; obj._fieldKeep; obj._other;", {
      compress: false,
      mangle: false,
      mangleProps: { include, exclude },
    });
    expect(ret.errors).toHaveLength(0);
    expect(ret.code).toBe("obj.e;obj._fieldKeep;obj._other;");
  });

  it.each([
    ["a RegExp-like object", { source: "^_", flags: "" }],
    ["RegExp.prototype", RegExp.prototype],
    ["another realm's RegExp.prototype", runInNewContext("RegExp.prototype")],
    ["an object inheriting from RegExp.prototype", Object.create(RegExp.prototype)],
    ["a Proxy of a RegExp", new Proxy(/^_/, {})],
  ])("rejects %s as a filter", (_, include) => {
    expect(() =>
      minifySync("test.js", "obj._field;", { mangleProps: { include: include as any } }),
    ).toThrow("Expected a RegExp object");
  });

  it("requires RegExp filters", () => {
    expect(() =>
      minifySync("test.js", "obj._field;", {
        mangleProps: { include: "^_" as any },
      }),
    ).toThrow(/RegExp/);
  });

  it.each([
    [{ include: /^(?!_keep)/ }, "Invalid mangleProps.include regex"],
    [{ include: /^_/g }, "Invalid mangleProps.include regex"],
    [{ include: /^_/, cache: { _field: true as any } }, "expected a string or false"],
    [
      { include: /^_/, cache: { ["__proto__"]: false } },
      "this original name cannot be used as a cache key",
    ],
    [{ include: /^_/, cache: { _field: "not-valid" } }, "must be an IdentifierName"],
    [{ include: /^_/, cache: { _field: "__proto__" } }, "must be an IdentifierName"],
    [
      { include: /^_/, cache: { _field: "constructor" } },
      "other than '__proto__', 'constructor', or 'prototype'",
    ],
    [
      { include: /^_/, cache: { _field: "prototype" } },
      "other than '__proto__', 'constructor', or 'prototype'",
    ],
  ])("rejects invalid options", (mangleProps, message) => {
    const ret = minifySync("test.js", "obj._field;", { mangleProps: mangleProps as any });
    expect(ret.errors).toHaveLength(1);
    expect(ret.errors[0].message).toContain(message);
    expect(ret.errors[0].codeframe).toBeNull();
    expect(ret.mangleCache).toBeUndefined();
  });
});

describe("worker", () => {
  it("should run", async () => {
    const code = await new Promise((resolve, reject) => {
      const worker = new Worker("./test/worker.mjs");
      worker.on("error", (err) => {
        reject(err);
      });
      worker.on("exit", (code) => {
        resolve(code);
      });
    });
    expect(code).toBe(0);
  });
});
