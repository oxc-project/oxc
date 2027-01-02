import { createRequire } from "node:module";
import v8 from "node:v8";
import vm from "node:vm";
import { describe, expect, it } from "vite-plus/test";

import { parseSync, Visitor, visitorKeys, type VisitorObject } from "../src-js/index.js";

let cachedGc: NodeJS.GCFunction | null = null;

function getGc(): NodeJS.GCFunction {
  if (cachedGc !== null) return cachedGc;
  v8.setFlagsFromString("--expose_gc");
  const gc: NodeJS.GCFunction = vm.runInNewContext("gc");
  cachedGc = gc;
  return gc;
}

async function collectGarbageUntilCollected(
  refs: WeakRef<object>[],
  remaining = 10,
): Promise<void> {
  if (remaining <= 0) return;
  await new Promise((resolve) => setTimeout(resolve, 0));
  await getGc()({ type: "major", execution: "async" });
  if (refs.every((ref) => ref.deref() === undefined)) return;
  await collectGarbageUntilCollected(refs, remaining - 1);
}

function createCountingHandler(captured: { count: number; payload: Uint8Array }): () => void {
  return () => {
    captured.count += 1 + captured.payload[0];
  };
}

function createPayloadHandler(captured: { payload: Uint8Array }, index = 0): () => number {
  return () => captured.payload[index];
}

describe("visit", () => {
  // oxlint-disable-next-line vitest/expect-expect
  it("empty visitor", () => {
    const code = "const x = { y: 123 }";
    const { program } = parseSync("test.js", code);
    const visitor = new Visitor({});
    visitor.visit(program);
  });

  describe("invalid visitor", () => {
    it("undefined visitor object", () => {
      expect(() => new Visitor(undefined!)).toThrow(new TypeError("Visitor must be an object"));
    });

    it("null visitor object", () => {
      expect(() => new Visitor(null)).toThrow(new TypeError("Visitor must be an object"));
    });

    it("boolean visitor object", () => {
      expect(() => new Visitor(true as unknown as VisitorObject)).toThrow(
        new TypeError("Visitor must be an object"),
      );
    });

    it("unknown type in entry", () => {
      expect(() => new Visitor({ Foo() {} } as VisitorObject)).toThrow(
        new Error("Unknown node type 'Foo' in visitor object"),
      );
    });

    it("unknown type in exit", () => {
      expect(() => new Visitor({ "Foo:exit"() {} } as VisitorObject)).toThrow(
        new Error("Unknown node type 'Foo' in visitor object"),
      );
    });

    it("invalid postfix", () => {
      expect(() => new Visitor({ "Identifier:foo"() {} } as VisitorObject)).toThrow(
        new Error("Unknown node type 'Identifier:foo' in visitor object"),
      );
    });

    it("non-function visitor property", () => {
      // @ts-expect-error - testing runtime error for non-function visitor property
      expect(() => new Visitor({ Program: 123 })).toThrow(
        new TypeError("'Program' property of visitor object is not a function"),
      );
    });

    it("recovers cleanly after mid-compilation error", () => {
      // `Literal` is a leaf node, so defining both entry and `:exit` populates
      // `visitFnArrayCache` and `mergedLeafVisitorTypeIds` before `Foo` throws.
      expect(
        () =>
          new Visitor({
            Program() {},
            Literal() {},
            "Literal:exit"() {},
            // @ts-expect-error - testing runtime error for unknown node type
            Foo() {},
          }),
      ).toThrow(new Error("Unknown node type 'Foo' in visitor object"));

      expect(
        () =>
          new Visitor({
            EmptyStatement() {},
            "EmptyStatement:exit"() {},
            Program: null,
          }),
      ).toThrow(new TypeError("'Program' property of visitor object is not a function"));

      const { program } = parseSync("test.js", "const x = 1;");

      // Empty visitor must remain a no-op (`hasActiveVisitors` was reset to `false`).
      // If `#compiledVisitor` were non-null, `walkProgram` would read `trapProgram.body` and throw.
      const emptyVisitor = new Visitor({});
      const { program: trapProgram } = parseSync("test.js", "const x = 1;");
      Object.defineProperty(trapProgram, "body", {
        get(): never {
          throw new Error("Empty visitor should not walk AST");
        },
      });
      expect(() => emptyVisitor.visit(trapProgram)).not.toThrow();

      // Subsequent valid visitor must compile and visit without stale merged type IDs.
      const visited: string[] = [];
      const visitor = new Visitor({
        Program(node) {
          visited.push(`enter: ${node.type}`);
        },
        Literal(node) {
          visited.push(`enter: ${node.type} ${node.value}`);
        },
        "Literal:exit"(node) {
          visited.push(`exit: ${node.type} ${node.value}`);
        },
        "Program:exit"(node) {
          visited.push(`exit: ${node.type}`);
        },
      });
      visitor.visit(program);

      expect(visited).toStrictEqual([
        "enter: Program",
        "enter: Literal 1",
        "exit: Literal 1",
        "exit: Program",
      ]);
    });

    it("resets non-leaf merged enter and exit state after multi-visitor compilation error", () => {
      const require = createRequire(import.meta.url);
      const visitorModule: {
        addVisitorToCompiled: (visitor: unknown) => void;
        createCompiledVisitor: () => unknown[];
        finalizeCompiledVisitor: () => boolean;
        resetCompiledVisitorState: () => void;
      } = require("../src-js/visit/visitor.js");
      const {
        addVisitorToCompiled,
        createCompiledVisitor,
        finalizeCompiledVisitor,
        resetCompiledVisitorState,
      } = visitorModule;

      expect(() => addVisitorToCompiled({ Program() {} })).toThrow(
        new Error("Compiled visitor is not initialized"),
      );

      expect(() => {
        createCompiledVisitor();
        try {
          addVisitorToCompiled({
            Program() {},
            "Program:exit"() {},
          });
          // Second visitor triggers `mergedEnterVisitorTypeIds` and `mergedExitVisitorTypeIds`
          // for non-leaf `Program`, then throws on `UnknownType`.
          addVisitorToCompiled({
            Program() {},
            "Program:exit"() {},
            UnknownType() {},
          });
          finalizeCompiledVisitor();
        } finally {
          resetCompiledVisitorState();
        }
      }).toThrow(new Error("Unknown node type 'UnknownType' in visitor object"));

      const { program } = parseSync("test.js", "let a = 1;");
      const visited: string[] = [];
      const visitor = new Visitor({
        Identifier(node) {
          visited.push(node.name);
        },
      });
      visitor.visit(program);
      expect(visited).toStrictEqual(["a"]);
    });
  });

  it("visit JS code", () => {
    const code = "const x = { y: 123 }";
    const { program } = parseSync("test.js", code);

    const visited: string[] = [];
    const visitor = new Visitor({
      Program(node) {
        visited.push(`enter: ${node.type}`);
      },
      "Program:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      VariableDeclaration(node) {
        visited.push(`enter: ${node.type}`);
      },
      "VariableDeclaration:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      VariableDeclarator(node) {
        visited.push(`enter: ${node.type}`);
      },
      "VariableDeclarator:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      Identifier(node) {
        visited.push(`enter: ${node.type} ${node.name}`);
      },
      "Identifier:exit"(node) {
        visited.push(`exit: ${node.type} ${node.name}`);
      },
      ObjectExpression(node) {
        visited.push(`enter: ${node.type}`);
      },
      "ObjectExpression:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      Property(node) {
        visited.push(`enter: ${node.type}`);
      },
      "Property:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      Literal(node) {
        visited.push(`enter: ${node.type} ${node.value}`);
      },
      "Literal:exit"(node) {
        visited.push(`exit: ${node.type} ${node.value}`);
      },
      // Should not be visited
      DebuggerStatement(node) {
        visited.push(`enter: ${node.type}`);
      },
      "DebuggerStatement:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      ClassExpression(node) {
        visited.push(`enter: ${node.type}`);
      },
      "ClassExpression:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
    });
    visitor.visit(program);

    expect(visited).toStrictEqual([
      "enter: Program",
      "enter: VariableDeclaration",
      "enter: VariableDeclarator",
      "enter: Identifier x",
      "exit: Identifier x",
      "enter: ObjectExpression",
      "enter: Property",
      "enter: Identifier y",
      "exit: Identifier y",
      "enter: Literal 123",
      "exit: Literal 123",
      "exit: Property",
      "exit: ObjectExpression",
      "exit: VariableDeclarator",
      "exit: VariableDeclaration",
      "exit: Program",
    ]);
  });

  it("visit TS code", () => {
    const code = "type T = string | Q;";
    const { program } = parseSync("test.ts", code);

    const visited: string[] = [];
    const visitor = new Visitor({
      Program(node) {
        visited.push(`enter: ${node.type}`);
      },
      "Program:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      TSTypeAliasDeclaration(node) {
        visited.push(`enter: ${node.type}`);
      },
      "TSTypeAliasDeclaration:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      Identifier(node) {
        visited.push(`enter: ${node.type} ${node.name}`);
      },
      "Identifier:exit"(node) {
        visited.push(`exit: ${node.type} ${node.name}`);
      },
      TSUnionType(node) {
        visited.push(`enter: ${node.type}`);
      },
      "TSUnionType:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      TSStringKeyword(node) {
        visited.push(`enter: ${node.type}`);
      },
      "TSStringKeyword:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      TSTypeReference(node) {
        visited.push(`enter: ${node.type}`);
      },
      "TSTypeReference:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      // Should not be visited
      DebuggerStatement(node) {
        visited.push(`enter: ${node.type}`);
      },
      "DebuggerStatement:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      ClassExpression(node) {
        visited.push(`enter: ${node.type}`);
      },
      "ClassExpression:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
    });
    visitor.visit(program);

    expect(visited).toStrictEqual([
      "enter: Program",
      "enter: TSTypeAliasDeclaration",
      "enter: Identifier T",
      "exit: Identifier T",
      "enter: TSUnionType",
      "enter: TSStringKeyword",
      "exit: TSStringKeyword",
      "enter: TSTypeReference",
      "enter: Identifier Q",
      "exit: Identifier Q",
      "exit: TSTypeReference",
      "exit: TSUnionType",
      "exit: TSTypeAliasDeclaration",
      "exit: Program",
    ]);
  });

  it("reuse visitor", () => {
    const visited: string[] = [];
    const visitor = new Visitor({
      Program(node) {
        visited.push(`enter: ${node.type}`);
      },
      "Program:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
      Identifier(node) {
        visited.push(`enter: ${node.type} ${node.name}`);
      },
      "Identifier:exit"(node) {
        visited.push(`exit: ${node.type} ${node.name}`);
      },
      // Should not be visited
      DebuggerStatement(node) {
        visited.push(`enter: ${node.type}`);
      },
      "DebuggerStatement:exit"(node) {
        visited.push(`exit: ${node.type}`);
      },
    });

    const code = "const x = { y: 123 }";
    const { program } = parseSync("test.js", code);
    visitor.visit(program);
    expect(visited).toStrictEqual([
      "enter: Program",
      "enter: Identifier x",
      "exit: Identifier x",
      "enter: Identifier y",
      "exit: Identifier y",
      "exit: Program",
    ]);

    visited.length = 0;

    const code2 = "let z";
    const program2 = parseSync("test.js", code2).program;
    visitor.visit(program2);
    expect(visited).toStrictEqual([
      "enter: Program",
      "enter: Identifier z",
      "exit: Identifier z",
      "exit: Program",
    ]);
  });

  it("keeps multiple concurrent Visitor instances independent", () => {
    const visited1: string[] = [];
    const visited2: string[] = [];

    const visitor1 = new Visitor({
      Program() {
        visited1.push("v1:enter:Program");
      },
      "Program:exit"() {
        visited1.push("v1:exit:Program");
      },
      Identifier(node) {
        visited1.push(`v1:Identifier:${node.name}`);
      },
    });

    const visitor2 = new Visitor({
      Program() {
        visited2.push("v2:enter:Program");
      },
      VariableDeclaration() {
        visited2.push("v2:VariableDeclaration");
      },
    });

    const { program } = parseSync("test.js", "const a = 1;");
    visitor1.visit(program);
    visitor2.visit(program);
    visitor1.visit(program);

    expect(visited1).toStrictEqual([
      "v1:enter:Program",
      "v1:Identifier:a",
      "v1:exit:Program",
      "v1:enter:Program",
      "v1:Identifier:a",
      "v1:exit:Program",
    ]);
    expect(visited2).toStrictEqual(["v2:enter:Program", "v2:VariableDeclaration"]);
  });

  it("releases visitor closures and captured state after Visitor becomes unreachable", async () => {
    const { program } = parseSync("test.js", "const x = 1;");

    function createAndRunVisitor(): WeakRef<object>[] {
      const nonLeafCaptured = { count: 0, payload: new Uint8Array(1024) };
      const leafSingleCaptured = { count: 0, payload: new Uint8Array(1024) };
      const leafMergedCaptured = { count: 0, payload: new Uint8Array(1024) };

      const visitor = new Visitor({
        Program: createCountingHandler(nonLeafCaptured),
        "Program:exit": createCountingHandler(nonLeafCaptured),
        VariableDeclaration: createCountingHandler(nonLeafCaptured),
        EmptyStatement: createCountingHandler(leafSingleCaptured),
        Literal: createCountingHandler(leafMergedCaptured),
        "Literal:exit": createCountingHandler(leafMergedCaptured),
      });

      visitor.visit(program);
      expect(nonLeafCaptured.count).toBe(3);
      expect(leafSingleCaptured.count).toBe(0);
      expect(leafMergedCaptured.count).toBe(2);

      return [
        new WeakRef(visitor),
        new WeakRef(nonLeafCaptured),
        new WeakRef(leafSingleCaptured),
        new WeakRef(leafMergedCaptured),
      ];
    }

    const refs = createAndRunVisitor();
    await collectGarbageUntilCollected(refs);

    for (const ref of refs) {
      expect(ref.deref()).toBeUndefined();
    }
  });

  it("releases visitor closures when Visitor construction throws partway through", async () => {
    function createFailingVisitor(): { error: unknown; refs: WeakRef<object>[] } {
      const nonLeafCaptured = { payload: new Uint8Array(1024) };
      const leafMergedCaptured = { payload: new Uint8Array(1024) };
      let caughtError: unknown;

      try {
        void new Visitor({
          Program: createPayloadHandler(nonLeafCaptured, 0),
          Literal: createPayloadHandler(leafMergedCaptured, 0),
          "Literal:exit": createPayloadHandler(leafMergedCaptured, 1),
          // @ts-expect-error - testing runtime error for unknown node type
          InvalidNodeType() {},
        });
      } catch (err) {
        caughtError = err;
      }

      return {
        error: caughtError,
        refs: [new WeakRef(nonLeafCaptured), new WeakRef(leafMergedCaptured)],
      };
    }

    const { error, refs } = createFailingVisitor();
    expect(error).toEqual(new Error("Unknown node type 'InvalidNodeType' in visitor object"));

    await collectGarbageUntilCollected(refs);

    for (const ref of refs) {
      expect(ref.deref()).toBeUndefined();
    }
  });
});

it("visitor keys", () => {
  expect(visitorKeys.Literal).toEqual([]);
  expect(visitorKeys.VariableDeclaration).toEqual(["declarations"]);
  expect(visitorKeys.ObjectPattern).toEqual(["decorators", "properties", "typeAnnotation"]);
  expect(visitorKeys.ParenthesizedExpression).toEqual(["expression"]);
  expect(visitorKeys.V8IntrinsicExpression).toEqual(["name", "arguments"]);
});

it("emits node keys in a stable order", () => {
  const { program } = parseSync(
    "test.ts",
    "const fn = async <T>(arg: T): Promise<T> => await arg;",
  );
  const [declaration] = program.body;
  if (declaration.type !== "VariableDeclaration") throw new Error("Expected variable declaration");
  const [{ init }] = declaration.declarations;
  if (init?.type !== "ArrowFunctionExpression") throw new Error("Expected arrow function");

  expect(Object.keys(init)).toStrictEqual([
    "type",
    "expression",
    "async",
    "typeParameters",
    "params",
    "returnType",
    "body",
    "id",
    "generator",
    "start",
    "end",
  ]);
});
