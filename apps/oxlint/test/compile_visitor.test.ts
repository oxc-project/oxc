// oxlint-disable jest/no-conditional-expect

import { afterEach, describe, expect, it, vi } from "vitest";
import {
  NODE_TYPES_COUNT,
  LEAF_NODE_TYPES_COUNT,
  NODE_TYPE_IDS_MAP,
} from "../src-js/generated/type_ids.ts";
import {
  activeVisitorMask0,
  activeVisitorMask1,
  activeVisitorMask2,
  activeVisitorMask3,
  activeVisitorMask4,
  activeVisitorMask5,
  addVisitorToCompiled,
  compiledVisitor,
  finalizeCompiledVisitor,
  recordRuleVisitor,
  recordSkippedRuleVisitor,
  resetCompiledVisitor,
  tryComputeStaticNodeTypeMask,
  VISITOR_CFG,
  VISITOR_EMPTY,
  VISITOR_NOT_EMPTY,
} from "../src-js/plugins/visitor.ts";

import type { Mock } from "vitest";
import type { RuleDetails } from "../src-js/plugins/load.ts";
import type { Node } from "../src-js/plugins/types.ts";
import type { CfgVisitFn, EnterExit, VisitFn } from "../src-js/plugins/visitor.ts";

const PROGRAM_TYPE_ID = NODE_TYPE_IDS_MAP.get("Program")!,
  EMPTY_STMT_TYPE_ID = NODE_TYPE_IDS_MAP.get("EmptyStatement")!,
  IDENTIFIER_TYPE_ID = NODE_TYPE_IDS_MAP.get("Identifier")!,
  JSX_IDENTIFIER_TYPE_ID = NODE_TYPE_IDS_MAP.get("JSXIdentifier")!,
  FUNC_DECL_TYPE_ID = NODE_TYPE_IDS_MAP.get("FunctionDeclaration")!,
  FUNC_EXPR_TYPE_ID = NODE_TYPE_IDS_MAP.get("FunctionExpression")!,
  ARROW_FUNC_TYPE_ID = NODE_TYPE_IDS_MAP.get("ArrowFunctionExpression")!;

// TODO: Add tests for CFG events

const SPAN: Node = {
  start: 0,
  end: 0,
  range: [0, 0],
  loc: {
    start: { line: 0, column: 0 },
    end: { line: 0, column: 0 },
  },
};

describe("compile visitor", () => {
  afterEach(() => {
    finalizeCompiledVisitor();
    resetCompiledVisitor();
  });

  it("throws if visitor is not an object", () => {
    const expectedErr = new TypeError("Visitor returned from `create` method must be an object");
    expect(() => (addVisitorToCompiled as any)()).toThrow(expectedErr);
    expect(() => addVisitorToCompiled(null as any)).toThrow(expectedErr);
    expect(() => addVisitorToCompiled(undefined as any)).toThrow(expectedErr);
    expect(() => addVisitorToCompiled(true as any)).toThrow(expectedErr);
    expect(() => addVisitorToCompiled("xyz" as any)).toThrow(expectedErr);
  });

  it("throws if visitor property is not a function", () => {
    const expectedErr = new TypeError("'Program' property of visitor object is not a function");
    expect(() => addVisitorToCompiled({ Program: null as any })).toThrow(expectedErr);
    expect(() => addVisitorToCompiled({ Program: undefined as any })).toThrow(expectedErr);
    expect(() => addVisitorToCompiled({ Program: true } as any)).toThrow(expectedErr);
    expect(() => addVisitorToCompiled({ Program: {} } as any)).toThrow(expectedErr);
  });

  it("accepts unknown visitor key", () => {
    expect(() => addVisitorToCompiled({ Foo() {} })).not.toThrow();
    expect(() => addVisitorToCompiled({ "Foo:exit"() {} })).not.toThrow();
  });

  describe("registers enter visitor", () => {
    it("for leaf node", () => {
      const enter = () => {};
      addVisitorToCompiled({ EmptyStatement: enter });
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      expect(compiledVisitor[EMPTY_STMT_TYPE_ID]).toBe(enter);
    });

    it("for non-leaf node", () => {
      const enter = () => {};
      addVisitorToCompiled({ Program: enter });
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

      const enterExit = compiledVisitor[PROGRAM_TYPE_ID] as EnterExit;
      expect(enterExit).toEqual({ enter, exit: null });
      expect(enterExit.enter).toBe(enter);
    });
  });

  describe("registers exit visitor", () => {
    it("for leaf node", () => {
      const exit = () => {};
      addVisitorToCompiled({ "EmptyStatement:exit": exit });
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      expect(compiledVisitor[EMPTY_STMT_TYPE_ID]).toBe(exit);
    });

    it("for non-leaf node", () => {
      const exit = () => {};
      addVisitorToCompiled({ "Program:exit": exit });
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

      const enterExit = compiledVisitor[PROGRAM_TYPE_ID] as EnterExit;
      expect(enterExit).toEqual({ enter: null, exit });
      expect(enterExit.exit).toBe(exit);
    });
  });

  describe("registers enter and exit visitors", () => {
    describe("for leaf node", () => {
      it("defined in order", () => {
        const enter = vi.fn(() => {});
        const exit = vi.fn(() => {});
        addVisitorToCompiled({ EmptyStatement: enter, "EmptyStatement:exit": exit });
        expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

        const node = { type: "EmptyStatement", ...SPAN };
        (compiledVisitor[EMPTY_STMT_TYPE_ID] as VisitFn)(node);
        expect(enter).toHaveBeenCalledWith(node);
        expect(exit).toHaveBeenCalledWith(node);
        expect(enter).toHaveBeenCalledBefore(exit);
      });

      it("defined in reverse order", () => {
        const enter = vi.fn(() => {});
        const exit = vi.fn(() => {});
        addVisitorToCompiled({ "EmptyStatement:exit": exit, EmptyStatement: enter });
        expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

        const node = { type: "EmptyStatement", ...SPAN };
        (compiledVisitor[EMPTY_STMT_TYPE_ID] as VisitFn)(node);
        expect(enter).toHaveBeenCalledWith(node);
        expect(exit).toHaveBeenCalledWith(node);
        expect(enter).toHaveBeenCalledBefore(exit);
      });
    });

    describe("for non-leaf node", () => {
      it("defined in order", () => {
        const enter = () => {};
        const exit = () => {};
        addVisitorToCompiled({ Program: enter, "Program:exit": exit });
        expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

        const enterExit = compiledVisitor[PROGRAM_TYPE_ID] as EnterExit;
        expect(enterExit).toEqual({ enter, exit });
        expect(enterExit.enter).toBe(enter);
        expect(enterExit.exit).toBe(exit);
      });

      it("defined in reverse order", () => {
        const enter = () => {};
        const exit = () => {};
        addVisitorToCompiled({ "Program:exit": exit, Program: enter });
        expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

        const enterExit = compiledVisitor[PROGRAM_TYPE_ID] as EnterExit;
        expect(enterExit).toEqual({ enter, exit });
        expect(enterExit.enter).toBe(enter);
        expect(enterExit.exit).toBe(exit);
      });
    });
  });

  describe("combines multiple visitors", () => {
    describe("for leaf node", () => {
      it("defined in order", () => {
        const enter1 = vi.fn(() => {});
        const exit1 = vi.fn(() => {});
        addVisitorToCompiled({ EmptyStatement: enter1, "EmptyStatement:exit": exit1 });

        const enter2 = vi.fn(() => {});
        const exit2 = vi.fn(() => {});
        addVisitorToCompiled({ EmptyStatement: enter2, "EmptyStatement:exit": exit2 });

        expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

        const node = { type: "EmptyStatement", ...SPAN };
        (compiledVisitor[EMPTY_STMT_TYPE_ID] as VisitFn)(node);
        expect(enter1).toHaveBeenCalledWith(node);
        expect(exit1).toHaveBeenCalledWith(node);
        expect(enter1).toHaveBeenCalledBefore(exit1);

        expect(enter2).toHaveBeenCalledWith(node);
        expect(exit2).toHaveBeenCalledWith(node);
        expect(enter2).toHaveBeenCalledBefore(exit2);
      });

      it("defined in reverse order", () => {
        const enter1 = vi.fn(() => {});
        const exit1 = vi.fn(() => {});
        addVisitorToCompiled({ "EmptyStatement:exit": exit1, EmptyStatement: enter1 });

        const enter2 = vi.fn(() => {});
        const exit2 = vi.fn(() => {});
        addVisitorToCompiled({ "EmptyStatement:exit": exit2, EmptyStatement: enter2 });

        expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

        const node = { type: "EmptyStatement", ...SPAN };
        (compiledVisitor[EMPTY_STMT_TYPE_ID] as VisitFn)(node);
        expect(enter1).toHaveBeenCalledWith(node);
        expect(exit1).toHaveBeenCalledWith(node);
        expect(enter1).toHaveBeenCalledBefore(exit1);

        expect(enter2).toHaveBeenCalledWith(node);
        expect(exit2).toHaveBeenCalledWith(node);
        expect(enter2).toHaveBeenCalledBefore(exit2);
      });

      it("defined in mixed order", () => {
        const enter1 = vi.fn(() => {});
        const exit1 = vi.fn(() => {});
        addVisitorToCompiled({ EmptyStatement: enter1, "EmptyStatement:exit": exit1 });

        const enter2 = vi.fn(() => {});
        const exit2 = vi.fn(() => {});
        addVisitorToCompiled({ "EmptyStatement:exit": exit2, EmptyStatement: enter2 });

        expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

        const node = { type: "EmptyStatement", ...SPAN };
        (compiledVisitor[EMPTY_STMT_TYPE_ID] as VisitFn)(node);
        expect(enter1).toHaveBeenCalledWith(node);
        expect(exit1).toHaveBeenCalledWith(node);
        expect(enter1).toHaveBeenCalledBefore(exit1);

        expect(enter2).toHaveBeenCalledWith(node);
        expect(exit2).toHaveBeenCalledWith(node);
        expect(enter2).toHaveBeenCalledBefore(exit2);
      });

      it("defined in mixed order 2", () => {
        const enter1 = vi.fn(() => {});
        const exit1 = vi.fn(() => {});
        addVisitorToCompiled({ "EmptyStatement:exit": exit1, EmptyStatement: enter1 });

        const enter2 = vi.fn(() => {});
        const exit2 = vi.fn(() => {});
        addVisitorToCompiled({ EmptyStatement: enter2, "EmptyStatement:exit": exit2 });

        expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

        const node = { type: "EmptyStatement", ...SPAN };
        (compiledVisitor[EMPTY_STMT_TYPE_ID] as VisitFn)(node);
        expect(enter1).toHaveBeenCalledWith(node);
        expect(exit1).toHaveBeenCalledWith(node);
        expect(enter1).toHaveBeenCalledBefore(exit1);

        expect(enter2).toHaveBeenCalledWith(node);
        expect(exit2).toHaveBeenCalledWith(node);
        expect(enter2).toHaveBeenCalledBefore(exit2);
      });
    });

    describe("for non-leaf node", () => {
      it("defined in order", () => {
        const enter1 = vi.fn(() => {});
        const exit1 = vi.fn(() => {});
        addVisitorToCompiled({ Program: enter1, "Program:exit": exit1 });

        const enter2 = vi.fn(() => {});
        const exit2 = vi.fn(() => {});
        addVisitorToCompiled({ Program: enter2, "Program:exit": exit2 });

        expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

        const enterExit = compiledVisitor[PROGRAM_TYPE_ID] as EnterExit;

        const enterNode = { type: "Program", ...SPAN };
        enterExit.enter!(enterNode);
        expect(enter1).toHaveBeenCalledWith(enterNode);
        expect(enter2).toHaveBeenCalledWith(enterNode);

        const exitNode = { type: "Program", ...SPAN };
        enterExit.exit!(exitNode);
        expect(exit1).toHaveBeenCalledWith(exitNode);
        expect(exit2).toHaveBeenCalledWith(exitNode);
      });

      it("defined in reverse order", () => {
        const enter1 = vi.fn(() => {});
        const exit1 = vi.fn(() => {});
        addVisitorToCompiled({ "Program:exit": exit1, Program: enter1 });

        const enter2 = vi.fn(() => {});
        const exit2 = vi.fn(() => {});
        addVisitorToCompiled({ "Program:exit": exit2, Program: enter2 });

        expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

        const enterExit = compiledVisitor[PROGRAM_TYPE_ID] as EnterExit;

        const enterNode = { type: "Program", ...SPAN };
        enterExit.enter!(enterNode);
        expect(enter1).toHaveBeenCalledWith(enterNode);
        expect(enter2).toHaveBeenCalledWith(enterNode);

        const exitNode = { type: "Program", ...SPAN };
        enterExit.exit!(exitNode);
        expect(exit1).toHaveBeenCalledWith(exitNode);
        expect(exit2).toHaveBeenCalledWith(exitNode);
      });

      it("defined in mixed order", () => {
        const enter1 = vi.fn(() => {});
        const exit1 = vi.fn(() => {});
        addVisitorToCompiled({ Program: enter1, "Program:exit": exit1 });

        const enter2 = vi.fn(() => {});
        const exit2 = vi.fn(() => {});
        addVisitorToCompiled({ "Program:exit": exit2, Program: enter2 });

        expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

        const enterExit = compiledVisitor[PROGRAM_TYPE_ID] as EnterExit;

        const enterNode = { type: "Program", ...SPAN };
        enterExit.enter!(enterNode);
        expect(enter1).toHaveBeenCalledWith(enterNode);
        expect(enter2).toHaveBeenCalledWith(enterNode);

        const exitNode = { type: "Program", ...SPAN };
        enterExit.exit!(exitNode);
        expect(exit1).toHaveBeenCalledWith(exitNode);
        expect(exit2).toHaveBeenCalledWith(exitNode);
      });

      it("defined in mixed order 2", () => {
        const enter1 = vi.fn(() => {});
        const exit1 = vi.fn(() => {});
        addVisitorToCompiled({ "Program:exit": exit1, Program: enter1 });

        const enter2 = vi.fn(() => {});
        const exit2 = vi.fn(() => {});
        addVisitorToCompiled({ Program: enter2, "Program:exit": exit2 });

        expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

        const enterExit = compiledVisitor[PROGRAM_TYPE_ID] as EnterExit;

        const enterNode = { type: "Program", ...SPAN };
        enterExit.enter!(enterNode);
        expect(enter1).toHaveBeenCalledWith(enterNode);
        expect(enter2).toHaveBeenCalledWith(enterNode);

        const exitNode = { type: "Program", ...SPAN };
        enterExit.exit!(exitNode);
        expect(exit1).toHaveBeenCalledWith(exitNode);
        expect(exit2).toHaveBeenCalledWith(exitNode);
      });
    });

    it("many visitors", () => {
      const enter1 = vi.fn(() => {});
      const exit1 = vi.fn(() => {});
      addVisitorToCompiled({ EmptyStatement: enter1, "EmptyStatement:exit": exit1 });

      const enter2 = vi.fn(() => {});
      const exit2 = vi.fn(() => {});
      addVisitorToCompiled({ EmptyStatement: enter2, "EmptyStatement:exit": exit2 });

      const enter3 = vi.fn(() => {});
      const exit3 = vi.fn(() => {});
      addVisitorToCompiled({ EmptyStatement: enter3, "EmptyStatement:exit": exit3 });

      const enter4 = vi.fn(() => {});
      const exit4 = vi.fn(() => {});
      addVisitorToCompiled({ EmptyStatement: enter4, "EmptyStatement:exit": exit4 });

      const enter5 = vi.fn(() => {});
      const exit5 = vi.fn(() => {});
      addVisitorToCompiled({ EmptyStatement: enter5, "EmptyStatement:exit": exit5 });

      const enter6 = vi.fn(() => {});
      const exit6 = vi.fn(() => {});
      addVisitorToCompiled({ EmptyStatement: enter6, "EmptyStatement:exit": exit6 });

      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

      const node = { type: "EmptyStatement", ...SPAN };
      (compiledVisitor[EMPTY_STMT_TYPE_ID] as VisitFn)(node);

      expect(enter1).toHaveBeenCalledWith(node);
      expect(exit1).toHaveBeenCalledWith(node);
      expect(enter1).toHaveBeenCalledBefore(exit1);

      expect(enter2).toHaveBeenCalledWith(node);
      expect(exit2).toHaveBeenCalledWith(node);
      expect(enter2).toHaveBeenCalledBefore(exit2);

      expect(enter3).toHaveBeenCalledWith(node);
      expect(exit3).toHaveBeenCalledWith(node);
      expect(enter3).toHaveBeenCalledBefore(exit3);

      expect(enter4).toHaveBeenCalledWith(node);
      expect(exit4).toHaveBeenCalledWith(node);
      expect(enter4).toHaveBeenCalledBefore(exit4);

      expect(enter5).toHaveBeenCalledWith(node);
      expect(exit5).toHaveBeenCalledWith(node);
      expect(enter5).toHaveBeenCalledBefore(exit5);

      expect(enter6).toHaveBeenCalledWith(node);
      expect(exit6).toHaveBeenCalledWith(node);
      expect(enter6).toHaveBeenCalledBefore(exit6);
    });
  });

  describe("selectors", () => {
    it("`*` adds visitor function for all node types", () => {
      const enter = vi.fn(() => {});
      const exit = vi.fn(() => {});
      addVisitorToCompiled({ "*": enter, "*:exit": exit });

      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

      for (const [typeName, typeId] of NODE_TYPE_IDS_MAP) {
        if (typeId >= NODE_TYPES_COUNT) continue; // Skip CFG events

        if (typeId < LEAF_NODE_TYPES_COUNT) {
          const node = { type: typeName, ...SPAN };
          (compiledVisitor[typeId] as VisitFn)(node);
          expect(enter).toHaveBeenCalledWith(node);
          expect(exit).toHaveBeenCalledWith(node);
        } else {
          const enterExit = compiledVisitor[typeId] as EnterExit;
          expect(enterExit.enter).toBe(enter);
          expect(enterExit.exit).toBe(exit);
        }
      }
    });

    it("`:matches` adds visitor function for all specified node types", () => {
      const enter = vi.fn(() => {});
      const exit = vi.fn(() => {});
      // List `EmptyStatement` twice to ensure it's deduped
      addVisitorToCompiled({
        ":matches(Program, EmptyStatement, EmptyStatement)": enter,
        ":matches(Program, EmptyStatement, EmptyStatement):exit": exit,
      });

      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

      const enterExit = compiledVisitor[PROGRAM_TYPE_ID] as EnterExit;
      expect(enterExit.enter).toBe(enter);
      expect(enterExit.exit).toBe(exit);

      const node = { type: "EmptyStatement", ...SPAN };
      (compiledVisitor[EMPTY_STMT_TYPE_ID] as VisitFn)(node);
      expect(enter).toHaveBeenCalledWith(node);
      expect(exit).toHaveBeenCalledWith(node);

      for (const typeId of NODE_TYPE_IDS_MAP.values()) {
        if ([PROGRAM_TYPE_ID, EMPTY_STMT_TYPE_ID].includes(typeId)) continue;
        expect(compiledVisitor[typeId]).toBeNull();
      }
    });

    it("`:matches` with attributes adds visitor function for all specified node types", () => {
      const enter = vi.fn(() => {});
      const exit = vi.fn(() => {});
      addVisitorToCompiled({
        ":matches(Program[type], EmptyStatement)": enter,
        ":matches(Program, EmptyStatement[type]):exit": exit,
      });

      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

      const enterExit = compiledVisitor[PROGRAM_TYPE_ID] as EnterExit;
      expect(enterExit.enter).not.toBe(enter);
      expect(enterExit.exit).not.toBe(exit);

      const enterNode = { type: "Program", ...SPAN };
      enterExit.enter!(enterNode);
      expect(enter).toHaveBeenCalledWith(enterNode);

      const exitNode = { type: "Program", ...SPAN };
      enterExit.exit!(exitNode);
      expect(exit).toHaveBeenCalledWith(exitNode);

      const node = { type: "EmptyStatement", ...SPAN };
      (compiledVisitor[EMPTY_STMT_TYPE_ID] as VisitFn)(node);
      expect(enter).toHaveBeenCalledWith(node);
      expect(exit).toHaveBeenCalledWith(node);

      for (const typeId of NODE_TYPE_IDS_MAP.values()) {
        if ([PROGRAM_TYPE_ID, EMPTY_STMT_TYPE_ID].includes(typeId)) continue;
        expect(compiledVisitor[typeId]).toBeNull();
      }
    });

    it("attributes adds visitor function for all node types, but filtered", () => {
      const enter = vi.fn(() => {});
      const exit = vi.fn(() => {});
      addVisitorToCompiled({
        "[name=foo]": enter,
        "[name=foo]:exit": exit,
      });

      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

      // Skip CFG events
      for (let typeId = 0; typeId < NODE_TYPES_COUNT; typeId++) {
        if (typeId < LEAF_NODE_TYPES_COUNT) {
          expect(compiledVisitor[typeId]).toBeTypeOf("function");
        } else {
          const enterExit = compiledVisitor[typeId] as EnterExit;
          expect(enterExit.enter).toBeTypeOf("function");
          expect(enterExit.exit).toBeTypeOf("function");
          expect(enterExit.enter).not.toBe(enter);
          expect(enterExit.exit).not.toBe(exit);
        }
      }

      const program = { type: "Program", ...SPAN };
      const programEnterExit = compiledVisitor[PROGRAM_TYPE_ID] as EnterExit;
      programEnterExit.enter!(program);
      programEnterExit.exit!(program);
      expect(enter).not.toHaveBeenCalled();
      expect(exit).not.toHaveBeenCalled();

      const identEnterExit = compiledVisitor[IDENTIFIER_TYPE_ID] as EnterExit;
      const jsxIdentVisit = compiledVisitor[JSX_IDENTIFIER_TYPE_ID] as VisitFn;

      let ident = { type: "Identifier", name: "bar", ...SPAN };
      identEnterExit.enter!(ident);
      identEnterExit.exit!(ident);
      expect(enter).not.toHaveBeenCalled();
      expect(exit).not.toHaveBeenCalled();

      ident = { type: "JSXIdentifier", name: "qux", ...SPAN };
      jsxIdentVisit(ident);
      expect(enter).not.toHaveBeenCalled();
      expect(exit).not.toHaveBeenCalled();

      ident = { type: "Identifier", name: "foo", ...SPAN };
      identEnterExit.enter!(ident);
      expect(enter).toHaveBeenCalledWith(ident);
      ident = { type: "Identifier", name: "foo", ...SPAN };
      identEnterExit.exit!(ident);
      expect(exit).toHaveBeenCalledWith(ident);

      ident = { type: "JSXIdentifier", name: "foo", ...SPAN };
      jsxIdentVisit(ident);
      expect(enter).toHaveBeenCalledWith(ident);
      expect(exit).toHaveBeenCalledWith(ident);
    });

    it("identifier with attribute adds visitor function for only specified node types, and filtered", () => {
      const enter = vi.fn(() => {});
      const exit = vi.fn(() => {});
      addVisitorToCompiled({
        "Identifier[name=foo]": enter,
        "Identifier[name=foo]:exit": exit,
      });

      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

      const identEnterExit = compiledVisitor[IDENTIFIER_TYPE_ID] as EnterExit;
      expect(identEnterExit.enter).toBeTypeOf("function");
      expect(identEnterExit.exit).toBeTypeOf("function");
      expect(identEnterExit.enter).not.toBe(enter);
      expect(identEnterExit.exit).not.toBe(exit);

      for (const typeId of NODE_TYPE_IDS_MAP.values()) {
        if (typeId === IDENTIFIER_TYPE_ID) continue;
        expect(compiledVisitor[typeId]).toBeNull();
      }

      let ident = { type: "Identifier", name: "bar", ...SPAN };
      identEnterExit.enter!(ident);
      identEnterExit.exit!(ident);
      expect(enter).not.toHaveBeenCalled();
      expect(exit).not.toHaveBeenCalled();

      ident = { type: "Identifier", name: "foo", ...SPAN };
      identEnterExit.enter!(ident);
      expect(enter).toHaveBeenCalledWith(ident);
      ident = { type: "Identifier", name: "foo", ...SPAN };
      identEnterExit.exit!(ident);
      expect(exit).toHaveBeenCalledWith(ident);
    });

    it("class adds visitor function only for node types in those classes", () => {
      type ClassName = "statement" | "declaration" | "pattern" | "expression" | "function";

      const enterStatement = vi.fn(() => {});
      const exitStatement = vi.fn(() => {});
      const enterDeclaration = vi.fn(() => {});
      const exitDeclaration = vi.fn(() => {});
      const enterPattern = vi.fn(() => {});
      const exitPattern = vi.fn(() => {});
      const enterExpression = vi.fn(() => {});
      const exitExpression = vi.fn(() => {});
      const enterFunction = vi.fn(() => {});
      const exitFunction = vi.fn(() => {});

      // `:pattern` and `:expression` are "complex" selectors.
      // Visit fns are wrapped for them. The rest of classes are simple.
      const classes = new Map<
        ClassName,
        { enter: Mock<VisitFn>; exit: Mock<VisitFn>; isComplex: boolean }
      >([
        ["statement", { enter: enterStatement, exit: exitStatement, isComplex: false }],
        ["declaration", { enter: enterDeclaration, exit: exitDeclaration, isComplex: false }],
        ["pattern", { enter: enterPattern, exit: exitPattern, isComplex: true }],
        ["expression", { enter: enterExpression, exit: exitExpression, isComplex: true }],
        ["function", { enter: enterFunction, exit: exitFunction, isComplex: false }],
      ]);

      function resetSpies() {
        for (const { enter, exit } of classes.values()) {
          enter.mockClear();
          exit.mockClear();
        }
      }

      addVisitorToCompiled({
        ":statement": enterStatement,
        ":statement:exit": exitStatement,
        ":declaration": enterDeclaration,
        ":declaration:exit": exitDeclaration,
        ":pattern": enterPattern,
        ":pattern:exit": exitPattern,
        ":expression": enterExpression,
        ":expression:exit": exitExpression,
        ":function": enterFunction,
        ":function:exit": exitFunction,
      });

      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

      for (const [typeName, typeId] of NODE_TYPE_IDS_MAP.entries()) {
        if (typeId >= NODE_TYPES_COUNT) continue; // Skip CFG events

        // Check that compiled visitor is set up correctly

        // Get classes that this node type matches
        const classNames: ClassName[] = [];

        if (typeName.endsWith("Statement")) {
          classNames.push("statement");
        } else if (typeName.endsWith("Declaration")) {
          // Declarations are also statements
          classNames.push("declaration", "statement");
        } else if (typeName.endsWith("Pattern")) {
          classNames.push("pattern");
        } else if (
          typeName.endsWith("Expression")
          || typeName.endsWith("Literal")
          || typeName === "Identifier"
          || typeName === "MetaProperty"
        ) {
          // Expressions are also patterns
          classNames.push("expression", "pattern");
        }

        if (
          ["FunctionDeclaration", "FunctionExpression", "ArrowFunctionExpression"].includes(
            typeName,
          )
        ) {
          classNames.push("function");
        }

        const visit = compiledVisitor[typeId];

        // If no classes match this node type, then visitor should be `null`
        if (classNames.length === 0) {
          expect(visit).toBeNull();
          continue;
        }

        // Check the compiler visitor for this type is what it should be.
        // Check that visit fns have/have not been wrapped/merged, depending on the class.
        if (
          classNames.length === 1 // Type is only matched by 1 class
          && typeId >= LEAF_NODE_TYPES_COUNT // Non leaf node
          && !classes.get(classNames[0])!.isComplex // Class is not complex
        ) {
          const enterExit = visit as EnterExit;
          const { enter, exit } = classes.get(classNames[0])!;
          expect(enterExit.enter).toBe(enter);
          expect(enterExit.exit).toBe(exit);
        } else {
          expect(visit).not.toBeNull();

          // Check visit fn has been wrapped/merged
          if (typeId < LEAF_NODE_TYPES_COUNT) {
            // Leaf node
            expect(typeof visit).toBe("function");

            for (const { enter, exit } of classes.values()) {
              expect(visit).not.toBe(enter);
              expect(visit).not.toBe(exit);
            }
          } else {
            // Non-leaf node
            expect(typeof visit).toBe("object");

            const enterExit = visit as EnterExit;
            expect(typeof enterExit.enter).toBe("function");
            expect(typeof enterExit.exit).toBe("function");

            for (const { enter, exit } of classes.values()) {
              expect(enterExit.enter).not.toBe(enter);
              expect(enterExit.enter).not.toBe(exit);
              expect(enterExit.exit).not.toBe(enter);
              expect(enterExit.exit).not.toBe(exit);
            }
          }
        }

        // Check that correct functions are called when visiting a node of this type
        const node = {
          type: typeName,
          parent: { type: "Program", ...SPAN },
          ...SPAN,
        };

        if (typeId < LEAF_NODE_TYPES_COUNT) {
          // Leaf node
          (visit as VisitFn)(node);

          for (const [className, { enter, exit }] of classes.entries()) {
            if (classNames.includes(className)) {
              expect(enter).toHaveBeenCalledWith(node);
              expect(exit).toHaveBeenCalledWith(node);
            } else {
              expect(enter).not.toHaveBeenCalled();
              expect(exit).not.toHaveBeenCalled();
            }
          }

          resetSpies();
        } else {
          // Non-leaf node
          const enterExit = visit as EnterExit;

          // Test enter
          enterExit.enter!(node);

          for (const [className, { enter, exit }] of classes.entries()) {
            if (classNames.includes(className)) {
              expect(enter).toHaveBeenCalledWith(node);
            } else {
              expect(enter).not.toHaveBeenCalled();
            }
            expect(exit).not.toHaveBeenCalled();
          }

          resetSpies();

          // Test exit
          enterExit.exit!(node);

          for (const [className, { enter, exit }] of classes.entries()) {
            expect(enter).not.toHaveBeenCalled();
            if (classNames.includes(className)) {
              expect(exit).toHaveBeenCalledWith(node);
            } else {
              expect(exit).not.toHaveBeenCalled();
            }
          }

          resetSpies();
        }
      }
    });

    it("combined", () => {
      const enter1 = vi.fn(() => {});
      const exit1 = vi.fn(() => {});
      addVisitorToCompiled({
        "FunctionDeclaration[name=foo]": enter1,
        "FunctionDeclaration[name=foo]:exit": exit1,
      });
      const enter2 = vi.fn(() => {});
      const exit2 = vi.fn(() => {});
      addVisitorToCompiled({
        ":function": enter2,
        // Check case insensitivity
        ":FunCtioN:exit": exit2,
      });

      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

      const funcDeclEnterExit = compiledVisitor[FUNC_DECL_TYPE_ID] as EnterExit;
      expect(funcDeclEnterExit.enter).toBeTypeOf("function");
      expect(funcDeclEnterExit.exit).toBeTypeOf("function");
      expect(funcDeclEnterExit.enter).not.toBe(enter1);
      expect(funcDeclEnterExit.enter).not.toBe(enter2);
      expect(funcDeclEnterExit.exit).not.toBe(exit1);
      expect(funcDeclEnterExit.exit).not.toBe(exit2);

      const funcExprEnterExit = compiledVisitor[FUNC_EXPR_TYPE_ID] as EnterExit;
      expect(funcExprEnterExit.enter).toBe(enter2);
      expect(funcExprEnterExit.exit).toBe(exit2);

      const arrowFuncEnterExit = compiledVisitor[ARROW_FUNC_TYPE_ID] as EnterExit;
      expect(arrowFuncEnterExit.enter).toBe(enter2);
      expect(arrowFuncEnterExit.exit).toBe(exit2);

      for (const typeId of NODE_TYPE_IDS_MAP.values()) {
        if ([FUNC_DECL_TYPE_ID, FUNC_EXPR_TYPE_ID, ARROW_FUNC_TYPE_ID].includes(typeId)) continue;
        expect(compiledVisitor[typeId]).toBeNull();
      }

      let arrowExpr = { type: "ArrowFunctionExpression", ...SPAN };
      arrowFuncEnterExit.enter!(arrowExpr);
      expect(enter2).toHaveBeenCalledWith(arrowExpr);
      arrowExpr = { type: "ArrowFunctionExpression", ...SPAN };
      arrowFuncEnterExit.exit!(arrowExpr);
      expect(exit2).toHaveBeenCalledWith(arrowExpr);
      expect(enter1).not.toHaveBeenCalled();
      expect(exit1).not.toHaveBeenCalled();

      let funcExpr = { type: "FunctionExpression", name: "foo", ...SPAN };
      funcExprEnterExit.enter!(funcExpr);
      expect(enter2).toHaveBeenCalledWith(funcExpr);
      funcExpr = { type: "FunctionExpression", name: "foo", ...SPAN };
      funcExprEnterExit.exit!(funcExpr);
      expect(exit2).toHaveBeenCalledWith(funcExpr);
      expect(enter1).not.toHaveBeenCalled();
      expect(exit1).not.toHaveBeenCalled();

      let funcDecl = { type: "FunctionDeclaration", name: "bar", ...SPAN };
      funcDeclEnterExit.enter!(funcDecl);
      expect(enter2).toHaveBeenCalledWith(funcDecl);
      funcDecl = { type: "FunctionDeclaration", name: "bar", ...SPAN };
      funcDeclEnterExit.exit!(funcDecl);
      expect(exit2).toHaveBeenCalledWith(funcDecl);
      expect(enter1).not.toHaveBeenCalled();
      expect(exit1).not.toHaveBeenCalled();

      funcDecl = { type: "FunctionDeclaration", name: "foo", ...SPAN };
      funcDeclEnterExit.enter!(funcDecl);
      expect(enter1).toHaveBeenCalledWith(funcDecl);
      expect(enter2).toHaveBeenCalledWith(funcDecl);
      funcDecl = { type: "FunctionDeclaration", name: "foo", ...SPAN };
      funcDeclEnterExit.exit!(funcDecl);
      expect(exit1).toHaveBeenCalledWith(funcDecl);
      expect(exit2).toHaveBeenCalledWith(funcDecl);
    });
  });

  describe("`finalizeCompiledVisitor` returns false if all visitors empty", () => {
    it("no visitors", () => {
      expect(finalizeCompiledVisitor()).toBe(VISITOR_EMPTY);
    });

    it("1 visitor", () => {
      addVisitorToCompiled({});
      expect(finalizeCompiledVisitor()).toBe(VISITOR_EMPTY);
    });

    it("multiple visitors", () => {
      addVisitorToCompiled({});
      addVisitorToCompiled({});
      addVisitorToCompiled({});
      expect(finalizeCompiledVisitor()).toBe(VISITOR_EMPTY);
    });
  });

  describe("cross-file CompiledVisitorPlan cache", () => {
    function makeCreateRuleDetails(): RuleDetails {
      return {
        visitor: null,
        lastShape: null,
        staticShape: undefined,
        staticFns: undefined,
      } as unknown as RuleDetails;
    }

    function makeCreateOnceRuleDetails(
      visitor: Record<string, (...args: any[]) => void>,
    ): RuleDetails {
      return {
        visitor,
        lastShape: null,
        staticShape: undefined,
        staticFns: undefined,
      } as unknown as RuleDetails;
    }

    it("reuses compiled visitor plan across files, empty `{}` skips, and shape changes", () => {
      const ruleA = makeCreateRuleDetails();
      const ruleB = makeCreateRuleDetails();

      const aFile1 = vi.fn();
      const bFile1 = vi.fn();
      recordRuleVisitor({ EmptyStatement: aFile1 }, ruleA);
      recordRuleVisitor({ Program: bFile1, "Program:exit": bFile1 }, ruleB);
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      const plan1Array = compiledVisitor;
      expect(plan1Array[EMPTY_STMT_TYPE_ID]).toBe(aFile1);
      expect((plan1Array[PROGRAM_TYPE_ID] as EnterExit).enter).toBe(bFile1);
      resetCompiledVisitor();

      // File 2: ruleB conditionally returns `{}` — reuses the exact same `plan1Array` instance
      const aFile2 = vi.fn();
      recordRuleVisitor({ EmptyStatement: aFile2 }, ruleA);
      recordRuleVisitor({}, ruleB);
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      expect(compiledVisitor).toBe(plan1Array);
      expect(compiledVisitor[EMPTY_STMT_TYPE_ID]).toBe(aFile2);
      expect((compiledVisitor[PROGRAM_TYPE_ID] as EnterExit).enter).toBeNull();
      expect((compiledVisitor[PROGRAM_TYPE_ID] as EnterExit).exit).toBeNull();
      resetCompiledVisitor();

      // File 3: both rules return `{}` — returns `VISITOR_EMPTY` without walking AST
      recordRuleVisitor({}, ruleA);
      recordRuleVisitor({}, ruleB);
      expect(finalizeCompiledVisitor()).toBe(VISITOR_EMPTY);
      resetCompiledVisitor();

      // File 4: ruleB switches to a distinct non-empty visitor shape, then back
      const aFile4 = vi.fn();
      const bFile4 = vi.fn();
      recordRuleVisitor({ EmptyStatement: aFile4 }, ruleA);
      recordRuleVisitor({ Identifier: bFile4 }, ruleB);
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      expect(compiledVisitor).not.toBe(plan1Array);
      expect((compiledVisitor[IDENTIFIER_TYPE_ID] as EnterExit).enter).toBe(bFile4);
      resetCompiledVisitor();
    });

    it("reserves empty slots when `createOnce` rules are skipped by `before()` returning `false`", () => {
      const fnA = vi.fn();
      const fnB = vi.fn();
      const ruleA = makeCreateOnceRuleDetails({ EmptyStatement: fnA });
      const ruleB = makeCreateOnceRuleDetails({ Program: fnB });

      // File 1: both `createOnce` rules run
      recordRuleVisitor(ruleA.visitor!, ruleA);
      recordRuleVisitor(ruleB.visitor!, ruleB);
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      const sharedArray = compiledVisitor;
      expect(sharedArray[EMPTY_STMT_TYPE_ID]).toBe(fnA);
      expect((sharedArray[PROGRAM_TYPE_ID] as EnterExit).enter).toBe(fnB);
      resetCompiledVisitor();

      // File 2: ruleB's `before()` returned `false`
      recordRuleVisitor(ruleA.visitor!, ruleA);
      recordSkippedRuleVisitor(ruleB);
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      expect(compiledVisitor).toBe(sharedArray);
      expect(compiledVisitor[EMPTY_STMT_TYPE_ID]).toBe(fnA);
      expect((compiledVisitor[PROGRAM_TYPE_ID] as EnterExit).enter).toBeNull();
      resetCompiledVisitor();
    });

    it("handles CFG events and avoids `VISITOR_CFG` on files where CFG rules return `{}`", () => {
      const codePathStartId = NODE_TYPE_IDS_MAP.get("onCodePathStart")!;
      expect(() => addVisitorToCompiled({ "onCodePathStart:exit"() {} } as any)).toThrow(
        "Invalid visitor key: `onCodePathStart:exit`",
      );

      const plainRule = makeCreateRuleDetails();
      const cfgRule = makeCreateRuleDetails();

      const plainFn1 = vi.fn();
      const cfgFn1 = vi.fn();
      const cfgFn2 = vi.fn();
      recordRuleVisitor({ EmptyStatement: plainFn1 }, plainRule);
      recordRuleVisitor({ onCodePathStart: cfgFn1 }, cfgRule);
      addVisitorToCompiled({ onCodePathStart: cfgFn2 });
      expect(finalizeCompiledVisitor()).toBe(VISITOR_CFG);

      const cfgHandler = compiledVisitor[codePathStartId] as CfgVisitFn;
      const fakePath = { id: "cp1" };
      cfgHandler(fakePath, SPAN);
      expect(cfgFn1).toHaveBeenCalledWith(fakePath, SPAN);
      expect(cfgFn2).toHaveBeenCalledWith(fakePath, SPAN);
      expect(cfgFn1).toHaveBeenCalledBefore(cfgFn2);
      resetCompiledVisitor();

      // File 2: `cfgRule` returns `{}` — must downgrade to `VISITOR_NOT_EMPTY` instead of running slow CFG walk
      const plainFn2 = vi.fn();
      recordRuleVisitor({ EmptyStatement: plainFn2 }, plainRule);
      recordRuleVisitor({}, cfgRule);
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      expect(compiledVisitor[EMPTY_STMT_TYPE_ID]).toBe(plainFn2);
      resetCompiledVisitor();
    });

    it("cleans up staged visitors cleanly after an error mid-compilation", () => {
      const ruleA = makeCreateRuleDetails();
      const ruleB = makeCreateRuleDetails();

      const leakedFn = vi.fn();
      recordRuleVisitor({ EmptyStatement: leakedFn }, ruleA);
      expect(() => recordRuleVisitor({ Program: 123 as any }, ruleB)).toThrow(
        "'Program' property of visitor object is not a function",
      );

      // Simulate `clearStateAfterError()`
      resetCompiledVisitor();

      // Next file must not invoke `leakedFn` from the failed file
      const cleanFn = vi.fn();
      recordRuleVisitor({ Program: cleanFn }, ruleB);
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      expect(compiledVisitor[EMPTY_STMT_TYPE_ID]).toBeNull();
      expect((compiledVisitor[PROGRAM_TYPE_ID] as EnterExit).enter).toBe(cleanFn);
      resetCompiledVisitor();
    });

    it("records rule timings accurately and coexists with untimed shapes", () => {
      const ruleA = makeCreateRuleDetails();
      const untimedFn = vi.fn();
      recordRuleVisitor({ "Identifier[name='foo']": untimedFn }, ruleA);
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      resetCompiledVisitor();

      const timingA = { ruleIndex: 0, durationMs: 0, calls: 0 };
      const timingB = { ruleIndex: 1, durationMs: 0, calls: 0 };
      const timedComplexFn = vi.fn();
      const timedPlainFn = vi.fn();
      recordRuleVisitor({ "Identifier[name='foo']": timedComplexFn }, ruleA, timingA);
      addVisitorToCompiled({ Identifier: timedPlainFn }, timingB);
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);

      const identEnter = (compiledVisitor[IDENTIFIER_TYPE_ID] as EnterExit).enter!;
      const barNode = { type: "Identifier", name: "bar", ...SPAN };
      const fooNode = { type: "Identifier", name: "foo", ...SPAN };

      identEnter(barNode);
      expect(timedPlainFn).toHaveBeenCalledTimes(1);
      expect(timedComplexFn).not.toHaveBeenCalled();
      // Selector check still ran inside `timingA`
      expect(timingA.calls).toBe(1);
      expect(timingB.calls).toBe(1);

      identEnter(fooNode);
      expect(timedPlainFn).toHaveBeenCalledTimes(2);
      expect(timedComplexFn).toHaveBeenCalledTimes(1);
      // Plain `Identifier` has lower specificity than `Identifier[name='foo']`
      expect(timedPlainFn).toHaveBeenCalledBefore(timedComplexFn);
      expect(timingA.calls).toBe(2);
      expect(timingB.calls).toBe(2);
      resetCompiledVisitor();
    });

    it("handles throwing visitor getters and skipped malformed `createOnce` visitors safely", () => {
      const ruleA = makeCreateRuleDetails();
      const throwingVisitor = {
        Program() {},
        get Identifier(): () => void {
          throw new Error("getter boom");
        },
      };
      expect(() => recordRuleVisitor(throwingVisitor, ruleA)).toThrow("getter boom");
      resetCompiledVisitor();

      // Malformed `createOnce` rule skipped by `before() === false` does not throw on skipped files
      const malformedOnce = makeCreateOnceRuleDetails({ "onCodePathStart:exit": vi.fn() });
      expect(() => recordSkippedRuleVisitor(malformedOnce)).not.toThrow();
      expect(finalizeCompiledVisitor()).toBe(VISITOR_EMPTY);
      resetCompiledVisitor();
    });

    it("computes per-file active ESTree node type masks and excludes skipped rules", () => {
      const getActiveMasks = () => [
        activeVisitorMask0,
        activeVisitorMask1,
        activeVisitorMask2,
        activeVisitorMask3,
        activeVisitorMask4,
        activeVisitorMask5,
      ];
      const hasTypeBit = (masks: number[], typeId: number) =>
        (masks[typeId >> 5] & (1 << (typeId & 31))) !== 0;

      const ruleA = makeCreateRuleDetails();
      const ruleB = makeCreateRuleDetails();

      // File 1: both `EmptyStatement` and `Program` active
      recordRuleVisitor({ EmptyStatement: vi.fn() }, ruleA);
      recordRuleVisitor({ Program: vi.fn() }, ruleB);
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      const sharedArray = compiledVisitor;
      let masks = getActiveMasks();
      expect(hasTypeBit(masks, EMPTY_STMT_TYPE_ID)).toBe(true);
      expect(hasTypeBit(masks, PROGRAM_TYPE_ID)).toBe(true);
      expect(hasTypeBit(masks, IDENTIFIER_TYPE_ID)).toBe(false);
      resetCompiledVisitor();
      expect(getActiveMasks()).toEqual([0, 0, 0, 0, 0, 0]);

      // File 2: `ruleB` returns `{}` — plan stays shared, but `PROGRAM_TYPE_ID` bit is NOT set in active mask
      recordRuleVisitor({ EmptyStatement: vi.fn() }, ruleA);
      recordRuleVisitor({}, ruleB);
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      expect(compiledVisitor).toBe(sharedArray);
      masks = getActiveMasks();
      expect(hasTypeBit(masks, EMPTY_STMT_TYPE_ID)).toBe(true);
      expect(hasTypeBit(masks, PROGRAM_TYPE_ID)).toBe(false);
      resetCompiledVisitor();

      // Wildcard `*` and attribute-only selectors set all 192 bits (`0xffffffff`)
      addVisitorToCompiled({ "*": vi.fn() });
      expect(finalizeCompiledVisitor()).toBe(VISITOR_NOT_EMPTY);
      expect(getActiveMasks()).toEqual([
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
      ]);
      resetCompiledVisitor();
    });

    it("precomputes static `createOnce` node masks and returns `null` for malformed visitors", () => {
      const validRule = makeCreateOnceRuleDetails({
        EmptyStatement: vi.fn(),
        ":matches(Identifier, JSXIdentifier)": vi.fn(),
      });
      const masks = tryComputeStaticNodeTypeMask(validRule)!;
      expect(masks).not.toBeNull();
      expect((masks[EMPTY_STMT_TYPE_ID >> 5] & (1 << (EMPTY_STMT_TYPE_ID & 31))) !== 0).toBe(true);
      expect((masks[IDENTIFIER_TYPE_ID >> 5] & (1 << (IDENTIFIER_TYPE_ID & 31))) !== 0).toBe(true);
      expect(
        (masks[JSX_IDENTIFIER_TYPE_ID >> 5] & (1 << (JSX_IDENTIFIER_TYPE_ID & 31))) !== 0,
      ).toBe(true);
      expect((masks[PROGRAM_TYPE_ID >> 5] & (1 << (PROGRAM_TYPE_ID & 31))) !== 0).toBe(false);
      // Reuses cached `staticShape`
      expect(validRule.staticShape).toBeDefined();

      const cfgRule = makeCreateOnceRuleDetails({ onCodePathStart: vi.fn() });
      expect(tryComputeStaticNodeTypeMask(cfgRule)).toEqual([
        0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff, 0xffffffff,
      ]);

      const malformedRule = makeCreateOnceRuleDetails({ Program: 123 as any });
      expect(tryComputeStaticNodeTypeMask(malformedRule)).toBeNull();
      expect(malformedRule.staticShape).toBeUndefined();
    });
  });
});
