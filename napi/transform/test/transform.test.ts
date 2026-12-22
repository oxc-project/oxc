import { createRequire } from "node:module";
import { runInNewContext } from "node:vm";
import { Worker } from "node:worker_threads";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { describe, expect, it, test } from "vitest";

import { HelperMode, transformSync, transform } from "../index";

describe("simple", () => {
  const code = "export class A<T> {}";

  it("matches output", () => {
    const ret = transformSync("test.ts", code, { sourcemap: true });
    expect(ret).toMatchObject({
      code: "export class A {}\n",
      errors: [],
      helpersUsed: {},
      map: {
        names: [],
        sources: ["test.ts"],
        sourcesContent: ["export class A<T> {}"],
        version: 3,
      },
    });
  });

  it("uses the `lang` option", () => {
    const ret = transformSync("test.vue", code, { lang: "ts" });
    expect(ret.code).toEqual("export class A {}\n");
  });

  it("uses the `declaration` option", () => {
    const ret = transformSync("test.ts", code, { typescript: { declaration: {} } });
    expect(ret.declaration).toEqual("export declare class A<T> {}\n");
  });

  it("uses the `sourcemap` option", () => {
    const ret = transformSync("test.ts", code, {
      typescript: { declaration: {} },
      sourcemap: true,
    });
    expect(ret.declarationMap).toMatchObject({
      names: [],
      sources: ["test.ts"],
      sourcesContent: ["export class A<T> {}"],
      version: 3,
    });
  });
});

describe("transform", () => {
  it("should produce the same result as sync transform", async () => {
    const sourceCode = `
      const add = (a, b) => a + b;
      console.log(add(1, 2));
    `;

    const syncResult = transformSync("test.js", sourceCode, { target: "es2015" });
    const asyncResult = await transform("test.js", sourceCode, { target: "es2015" });

    expect(asyncResult.code).toEqual(syncResult.code);
    expect(asyncResult.errors).toEqual(syncResult.errors);
    expect(asyncResult.helpersUsed).toEqual(syncResult.helpersUsed);
  });
});

describe("transformSync", () => {
  it("should not transform by default", () => {
    const cases = [
      "() => {};",
      "a ** b;",
      "async function foo() {}",
      "({ ...x });",
      "try {} catch {}",
      "a ?? b;",
      "a ||= b;",
      "class foo {\n\tstatic {}\n}",
    ];
    for (const code of cases) {
      const ret = transformSync("test.ts", code);
      expect(ret.code.trim()).toEqual(code);
    }
  });
});

describe("target", () => {
  const data = [
    ["es6", "a ** b;\n"],
    ["es2015", "a ** b;\n"],
    ["es2016", "async function foo() {}\n"],
    ["es2017", "({ ...x });\n"],
    ["es2017", "try {} catch {}\n"],
    ["es2019", "a?.b;\n"],
    ["es2019", "a ?? b;\n"],
    ["es2021", "class foo {\n\tstatic {}\n}\n"],
    ["es2025", "using handlerSync = openSync();\n"],
  ];

  test.each(data)("transform %s", (target, code) => {
    // Also test array syntax. Use .mjs for explicit ESM.
    const ret = transformSync("test.mjs", code, { target: [target] });
    expect(ret.errors.length).toBe(0);
    expect(ret.code).toBeDefined();
    expect(ret.code).not.toEqual(code);
  });

  test.each(data)("no transform esnext: %s", (_target, code) => {
    const ret = transformSync("test.mjs", code, { target: "esnext" });
    expect(ret.errors.length).toBe(0);
    expect(ret.code).toBeDefined();
    expect(ret.code).toEqual(code);
  });

  it("should turn off class propertiers because plugin is not ready", () => {
    const code = "class Foo {\n\t#a;\n}\n";
    const ret = transformSync("test.mjs", code, { target: "es2015" });
    expect(ret.errors.length).toBe(0);
    expect(ret.code).toBeDefined();
    expect(ret.code).toMatchInlineSnapshot(`
      "import _classPrivateFieldInitSpec from "@oxc-project/runtime/helpers/classPrivateFieldInitSpec";
      var _a = /* @__PURE__ */ new WeakMap();
      class Foo {
      	constructor() {
      		_classPrivateFieldInitSpec(this, _a, void 0);
      	}
      }
      "
    `);
  });
});

describe("helpers", () => {
  const data: Array<[HelperMode, string]> = [
    [HelperMode.External, "babelHelpers.objectSpread2({}, x);\n"],
    [
      HelperMode.Runtime,
      'import _objectSpread from "@oxc-project/runtime/helpers/objectSpread2";\n_objectSpread({}, x);\n',
    ],
  ];

  test.each(data)("%s", (mode, expected) => {
    const code = `({ ...x })`;
    const ret = transformSync("test.mjs", code, {
      target: "es2015",
      helpers: { mode },
    });
    expect(ret.code).toEqual(expected);
    expect(ret.helpersUsed).toStrictEqual({
      objectSpread2: "@oxc-project/runtime/helpers/objectSpread2",
    });
  });
});

describe("modules", () => {
  it("should transform `export =` and `import =`", () => {
    const code = `
export = function foo (): void {}
import bar = require('bar')
console.log(bar)
`;
    const ret = transformSync("test.ts", code, {
      typescript: {
        declaration: {},
      },
    });
    expect(ret.code).toMatchInlineSnapshot(`
      "module.exports = function foo() {};
      const bar = require("bar");
      console.log(bar);
      "
    `);
    expect(ret.declaration).toEqual("declare const _default: () => void;\nexport = _default;\n");
  });
});

describe("jsx", () => {
  const code = `const foo: Foo = <div/>`;

  it("enables jsx transform by default", () => {
    const ret = transformSync("test.tsx", code, { sourceType: "module" });
    expect(ret.code).toMatchInlineSnapshot(`
      "import { jsx as _jsx } from "react/jsx-runtime";
      const foo = /* @__PURE__ */ _jsx("div", {});
      "
    `);
  });

  it("configures jsx", () => {
    const ret = transformSync("test.tsx", code, {
      sourceType: "module",
      jsx: {
        importSource: "xxx",
      },
    });
    expect(ret.code).toMatchInlineSnapshot(`
      "import { jsx as _jsx } from "xxx/jsx-runtime";
      const foo = /* @__PURE__ */ _jsx("div", {});
      "
    `);
  });

  it("can preserve jsx transform", () => {
    const ret = transformSync("test.tsx", code, {
      sourceType: "module",
      jsx: "preserve",
    });
    expect(ret.code).toEqual("const foo = <div />;\n");
  });
});

describe("react refresh plugin", () => {
  const code = `import { useState } from "react";
  export const App = () => {
    const [count, setCount] = useState(0);
    return <button onClick={() => setCount(count + 1)}>count is {count}</button>;
  };`;

  it("matches output", () => {
    const ret = transformSync("test.tsx", code, { jsx: { refresh: {} } });
    expect(ret.code).toMatchInlineSnapshot(
      `
      "import { useState } from "react";
      import { jsxs as _jsxs } from "react/jsx-runtime";
      var _s = $RefreshSig$();
      export const App = () => {
      	_s();
      	const [count, setCount] = useState(0);
      	return /* @__PURE__ */ _jsxs("button", {
      		onClick: () => setCount(count + 1),
      		children: ["count is ", count]
      	});
      };
      _s(App, "oDgYfYHkD9Wkv4hrAPCkI/ev3YU=");
      _c = App;
      var _c;
      $RefreshReg$(_c, "App");
      "
    `,
    );
  });
});

describe("define plugin", () => {
  it("matches output", () => {
    const code = 'if (process.env.NODE_ENV === "production") { foo; }';
    const ret = transformSync("test.tsx", code, {
      define: {
        "process.env.NODE_ENV": '"development"',
      },
    });
    expect(ret.code).toEqual("");
  });

  it("handles typescript declare global", () => {
    const code = "declare let __TEST_DEFINE__: string; console.log({ __TEST_DEFINE__ });";
    const ret = transformSync("test.ts", code, {
      define: {
        __TEST_DEFINE__: '"replaced"',
      },
    });
    expect(ret.code).toEqual('console.log({ __TEST_DEFINE__: "replaced" });\n');
  });

  it("replaces undefined", () => {
    const code = "new Foo()";
    const ret = transformSync("test.js", code, {
      define: {
        Foo: "undefined",
      },
    });
    // Replaced `undefined` with `void 0` by DCE.
    expect(ret.code).toEqual("new (void 0)();\n");
  });

  it("keeps debugger", () => {
    const code = "Foo; debugger;";
    const ret = transformSync("test.js", code, {
      define: {
        Foo: "Bar",
      },
    });
    expect(ret.code).toEqual("Bar;\ndebugger;\n");
  });

  it("does not render error in a value against the source text", async () => {
    // Position of the error is an offset into the value `1 +`, not into the source text
    const code = "const first = 'aaa';\nconst second = 'bbb';\n";
    const options = { define: { Foo: "1 +" } };

    for (const ret of [
      transformSync("test.js", code, options),
      await transform("test.js", code, options),
    ]) {
      expect(ret.errors.length).toBe(1);
      expect(ret.errors[0].message).toBe(
        "The define value `1 +` for key `Foo` is not a valid expression: Unexpected token",
      );
      expect(ret.errors[0].codeframe).toBeNull();
    }
  });
});

describe("inject plugin", () => {
  const code = "let _ = Object.assign";

  it("matches output", () => {
    const ret = transformSync("test.tsx", code, {
      inject: {
        "Object.assign": "foo",
      },
    });
    expect(ret.code).toEqual(
      'import $inject_Object_assign from "foo";\nlet _ = $inject_Object_assign;\n',
    );
  });

  it("escapes quotes in source module name", () => {
    const code = "console.log(a)";
    const ret = transformSync("test.tsx", code, {
      inject: {
        a: 'foo"',
      },
    });
    expect(ret.code).toEqual('import a from "foo\\"";\nconsole.log(a);\n');
  });
});

describe("standard decorators", () => {
  it("preserves decorators and auto-accessors while stripping types when disabled", () => {
    const ret = transformSync(
      "test.ts",
      `
        @decorate class Example<T> {
          @decorate value: number = 1;
          @decorate accessor count: number = 2;
          @decorate method(value: T): T { return value; }
        }
        class Plain { accessor value: number = 1; }
      `,
      { target: "esnext", decorator: { lower: false } },
    );
    expect(ret.errors).toEqual([]);
    expect(ret.helpersUsed).toEqual({});
    expect(ret.code.match(/@decorate/g)).toHaveLength(4);
    expect(ret.code).toContain("class Example {");
    expect(ret.code).toContain("value = 1;");
    expect(ret.code).toContain("accessor count = 2;");
    expect(ret.code).toContain("accessor value = 1;");
    expect(ret.code).toContain("method(value) {");
    expect(ret.code).not.toContain(": number");
    expect(ret.code).not.toContain(": T");
  });

  it("follows the target and honors the lower override", () => {
    const code = "@decorate class Example { @decorate method() {} }";

    for (const options of [{}, { target: "esnext" }]) {
      const preserved = transformSync("test.js", code, options);
      expect(preserved.errors).toEqual([]);
      expect(preserved.code).toContain("@decorate");
      expect(preserved.code).not.toContain("decorateElement");
      expect(preserved.helpersUsed).toEqual({});
    }

    const implicit = transformSync("test.js", code, { target: "es2015" });
    expect(implicit.errors).toEqual([]);
    expect(implicit.code).not.toContain("@decorate");
    expect(implicit.code).toContain("decorateElement");

    const explicit = transformSync("test.js", code, {
      target: "esnext",
      decorator: { lower: true },
    });
    expect(explicit.errors).toEqual([]);
    expect(explicit.code).not.toContain("@decorate");
    expect(explicit.code).toContain("decorateElement");
    expect(explicit.helpersUsed).toEqual(implicit.helpersUsed);
  });

  it("keeps unrelated target transforms enabled when standard lowering is disabled", () => {
    const ret = transformSync(
      "test.js",
      "function run() { using resource = acquire(); @decorate class Example { @decorate method() {} } return Example; }",
      { target: "es2022", decorator: { lower: false } },
    );
    expect(ret.errors).toEqual([]);
    expect(ret.code).toContain("@decorate");
    expect(ret.code).toContain("usingCtx");
    expect(ret.code).not.toContain("using resource");
    expect(ret.code).not.toContain("decorateElement");
  });

  test.each(["esnext", "es2015"])("runs through the public API targeting %s", (target) => {
    const ret = transformSync(
      "test.js",
      `
        const calls = [];
        const holder = {
          decorate(value, context) {
            if (this !== holder) throw new Error("Lost decorator receiver");
            calls.push(context.name);
            return value;
          }
        };
        const Decorated = @holder.decorate class {
          @holder.decorate #value = 1;
          static accessor count = 2;
          get value() { return this.#value; }
        };
        const result = [calls, new Decorated().value, Decorated.count];
      `,
      {
        target,
        decorator: target === "esnext" ? { lower: true } : undefined,
        sourceType: "script",
        helpers: { mode: HelperMode.Runtime },
      },
    );
    expect(ret.errors).toEqual([]);
    const require = createRequire(import.meta.url);
    const result = runInNewContext(`${ret.code}\nresult;`, { require });
    expect(result).toEqual([["#value", "Decorated"], 1, 2]);
  });
});

describe("legacy decorator", () => {
  it("matches output", () => {
    const code = `
      export default @dce class C {
        @dce
        prop = 0;
        method(@dce param) {}
      }
    `;
    const ret = transformSync("test.tsx", code, {
      decorator: {
        legacy: true,
      },
    });
    expect(ret.code).toMatchInlineSnapshot(`
      "import _decorate from "@oxc-project/runtime/helpers/decorate";
      import _decorateParam from "@oxc-project/runtime/helpers/decorateParam";
      let C = class C {
      	prop = 0;
      	method(param) {}
      };
      _decorate([dce], C.prototype, "prop", void 0);
      _decorate([_decorateParam(0, dce)], C.prototype, "method", null);
      C = _decorate([dce], C);
      export default C;
      "
    `);
  });

  describe("emitDecoratorMetadata", () => {
    it("matches output", () => {
      const code = `
    export default @dce class C {
      @dce
      prop = 0;
      method(@dce param) {}
    }
  `;
      const ret = transformSync("test.tsx", code, {
        decorator: {
          legacy: true,
          emitDecoratorMetadata: true,
        },
      });
      expect(ret.code).toMatchInlineSnapshot(`
        "import _decorateMetadata from "@oxc-project/runtime/helpers/decorateMetadata";
        import _decorate from "@oxc-project/runtime/helpers/decorate";
        import _decorateParam from "@oxc-project/runtime/helpers/decorateParam";
        let C = class C {
        	prop = 0;
        	method(param) {}
        };
        _decorate([dce, _decorateMetadata("design:type", Object)], C.prototype, "prop", void 0);
        _decorate([
        	_decorateParam(0, dce),
        	_decorateMetadata("design:type", Function),
        	_decorateMetadata("design:paramtypes", [Object]),
        	_decorateMetadata("design:returntype", void 0)
        ], C.prototype, "method", null);
        C = _decorate([dce], C);
        export default C;
        "
      `);
    });
  });

  describe("strictNullChecks", () => {
    const code = `
      class Source {
        @dce prop!: string | null;
      }
    `;

    it("emits Object by default (strictNullChecks: true)", () => {
      const ret = transformSync("test.ts", code, {
        sourceType: "module",
        decorator: {
          legacy: true,
          emitDecoratorMetadata: true,
        },
      });
      expect(ret.code).toMatchInlineSnapshot(`
        "import _decorateMetadata from "@oxc-project/runtime/helpers/decorateMetadata";
        import _decorate from "@oxc-project/runtime/helpers/decorate";
        class Source {
        	prop;
        }
        _decorate([dce, _decorateMetadata("design:type", Object)], Source.prototype, "prop", void 0);
        "
      `);
    });

    it("elides null/undefined from union when strictNullChecks: false", () => {
      const ret = transformSync("test.ts", code, {
        sourceType: "module",
        decorator: {
          legacy: true,
          emitDecoratorMetadata: true,
          strictNullChecks: false,
        },
      });
      expect(ret.code).toMatchInlineSnapshot(`
        "import _decorateMetadata from "@oxc-project/runtime/helpers/decorateMetadata";
        import _decorate from "@oxc-project/runtime/helpers/decorate";
        class Source {
        	prop;
        }
        _decorate([dce, _decorateMetadata("design:type", String)], Source.prototype, "prop", void 0);
        "
      `);
    });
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

describe("typescript", () => {
  describe("options", () => {
    test("removeClassFieldsWithoutInitializer", () => {
      const code = `
        class Foo {
          a: number;
          b: number = 1;
        }
      `;
      const ret = transformSync("test.ts", code, {
        typescript: {
          removeClassFieldsWithoutInitializer: true,
        },
      });
      expect(ret.code).toMatchInlineSnapshot(`
        "class Foo {
        	b = 1;
        }
        "
      `);
    });

    test("optimizeConstEnums", () => {
      const code = `
        const enum Color { Red = 1, Green, Blue }
        console.log(Color.Red, Color.Green, Color.Blue);
      `;
      const ret = transformSync("test.ts", code, {
        typescript: {
          optimizeConstEnums: true,
        },
      });
      expect(ret.code).toEqual("console.log(1, 2, 3);\n");
    });

    test("optimizeEnums", () => {
      const code = `
        enum Status { Active = 1, Inactive = 2 }
        console.log(Status.Active, Status.Inactive);
      `;
      const ret = transformSync("test.ts", code, {
        typescript: {
          optimizeEnums: true,
        },
      });
      expect(ret.code).toEqual("console.log(1, 2);\n");
    });

    test("align `useDefineForClassFields: false`", () => {
      const code = `
        class Foo {
          a: number;
          b: number = 1;
          @dec
          c: number;
        }
        class StaticFoo {
          static a: number;
          static b: number = 1;
          @dec
          static c: number;
        }
      `;
      const ret = transformSync("test.ts", code, {
        sourceType: "module",
        assumptions: {
          setPublicClassFields: true,
        },
        target: "es2020",
        typescript: {
          removeClassFieldsWithoutInitializer: true,
        },
        decorator: {
          legacy: true,
        },
      });
      expect(ret.code).toMatchInlineSnapshot(`
        "import _decorate from "@oxc-project/runtime/helpers/decorate";
        class Foo {
        	constructor() {
        		this.b = 1;
        	}
        }
        _decorate([dec], Foo.prototype, "c", void 0);
        class StaticFoo {}
        StaticFoo.b = 1;
        _decorate([dec], StaticFoo, "c", void 0);
        "
      `);
    });
  });
});

describe("styled-components", () => {
  test("matches output", () => {
    const code = `
      import styled, { css } from 'styled-components';

      styled.div\`color: red;\`;
      const v = css(["color: red;"]);
    `;
    const ret = transformSync("test.js", code, {
      plugins: {
        styledComponents: {
          pure: true,
        },
      },
    });
    expect(ret.code).toMatchInlineSnapshot(`
			"import styled, { css } from "styled-components";
			styled.div.withConfig({
				displayName: "test",
				componentId: "sc-122lpu-0"
			})\`color:red;\`;
			const v = /* @__PURE__ */ css(["color: red;"]);
			"
		`);
  });

  // https://github.com/oxc-project/oxc/issues/30335
  test("componentId does not depend on the file path", () => {
    const code = `
      import styled from 'styled-components';
      const Bar = styled.header\`color: red;\`;
    `;
    const options = { plugins: { styledComponents: { ssr: true } } };
    // The same project checked out at different absolute paths must produce the
    // same componentIds.
    const root = fs.mkdtempSync(path.join(os.tmpdir(), "oxc-transform-test-"));
    try {
      const outputs = ["proj-a", "proj-b", "deeper/x/y/proj-a"].map((dir) => {
        const projectRoot = path.join(root, dir);
        fs.mkdirSync(projectRoot, { recursive: true });
        fs.writeFileSync(path.join(projectRoot, "package.json"), '{ "name": "ssg-sample" }');
        const filename = path.join(projectRoot, "src/components/Header.jsx");
        return transformSync(filename, code, options);
      });
      for (const output of outputs) {
        expect(output.code).toEqual(outputs[0].code);
        expect(output.code).toContain("componentId");
      }
    } finally {
      fs.rmSync(root, { recursive: true, force: true });
    }
  });
});
