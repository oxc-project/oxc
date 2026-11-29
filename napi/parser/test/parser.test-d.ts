import { assertType, describe, it } from "vitest";

import type { Node, Statement, TSModuleBlock, TSModuleDeclaration } from "../src-js/index.js";
import { parseSync } from "../src-js/index.js";

describe("parse", () => {
  const code = "/* comment */ foo";

  it("checks type", async () => {
    const ret = parseSync("test.js", code);
    assertType<Statement>(ret.program.body[0]);
  });

  // oxlint-disable-next-line jest/expect-expect
  it("Node type", () => {
    function example(node: Node) {
      node.type satisfies string;
      switch (node.type) {
        case "FunctionDeclaration": {
          example(node.body);
          break;
        }
        case "BlockStatement": {
          for (const child of node.body) {
            example(child);
          }
          break;
        }
      }
    }
    const ret = parseSync("test.js", code);
    example(ret.program);
  });

  // oxlint-disable-next-line jest/expect-expect
  it("body-less module declaration has no `body` key", () => {
    const ret = parseSync("shims.d.ts", "declare module '*.css';");
    const statement = ret.program.body[0] as TSModuleDeclaration;
    // Both serializers omit the `body` key for `declare module 'x';`, so the
    // value is `undefined` - never `null`. TS-ESTree types it as
    // `body?: TSModuleBlock`, so the type must mark the field optional.
    type AssertTrue<T extends true> = T;
    type _bodyIsOptional = AssertTrue<{} extends Pick<TSModuleDeclaration, "body"> ? true : false>;
    const body: TSModuleBlock | undefined = statement.body;
    body satisfies TSModuleBlock | undefined;
  });
});
