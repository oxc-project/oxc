// Classes.

import { printIdentifier } from "./identifier.ts";
import {
  splitComments,
  containsLineBreak,
  printBefore,
  printBeforeToken,
  endsWithLine,
  printTrailing,
  printLeading,
  printDangling,
  printStatementLeading,
  printStandalone,
} from "./comments.ts";
import { debugAssert, typeAssertIs } from "../asserts.ts";
import { printPropertyKey } from "./binding_pattern.ts";
import {
  CAT_CLOSE_BRACKET,
  CAT_IDENT,
  CAT_OP_UN_NOT,
  CAT_OTHER,
  CAT_QUESTION,
  CAT_START_OF_STMT,
} from "./categories.ts";
import {
  debugAssertLastFresh,
  markMapStart,
  write,
  writeIdent,
  writeNoLast,
  writeWithMap,
  writeWithMapEnd,
  writeWithMapNoLast,
} from "./write.ts";
import { printExpression } from "./expression.ts";
import { printFunctionBody, printParenParams } from "./function.ts";
import { withoutParens } from "./parens.ts";
import { printSpaceBeforeIdentifier } from "./space.ts";
import { printIndent } from "./indent.ts";
import { CTX_NONE } from "./operators.ts";
import { PREC_CALL, PREC_COMMA, PREC_LOWEST, PREC_POSTFIX } from "./precedence.ts";
import { printStatement } from "./statement.ts";
import {
  printTSIndexSignature,
  printTypeAnnotation,
  printTypeArguments,
  printTypeParameters,
} from "./typescript.ts";
import { throwUnknownNode } from "./types.ts";

import type { State } from "../state.ts";
import type {
  AccessorPropertyNode,
  MethodDefinitionNode,
  PropertyDefinitionNode,
} from "./types.ts";
import type * as ESTree from "../../../../npm/oxc-types/types.d.ts";

/**
 * Print a class declaration or expression, decorators and heritage clauses included.
 *
 * A class expression is parenthesized where the statement or an `export default` starts with it,
 * as `printFunction` does for functions.
 *
 * @param node - Class
 * @param state - Printer state
 */
export function printClass(node: ESTree.Class, state: State): void {
  let wrap = false;
  if (node.type === "ClassExpression") {
    debugAssertLastFresh(state);
    // `CAT_START_OF_STMT` or `CAT_START_OF_DEFAULT_EXPORT`, which are adjacent - see `categories.ts`
    wrap = (state.last | 1) === CAT_START_OF_STMT;
  }
  if (wrap) write(state, "(", CAT_OTHER);

  const { decorators } = node;
  if (decorators != null && decorators.length > 0) printDecorators(decorators, state);

  printSpaceBeforeIdentifier(state);

  const declare = TS && node.declare;
  const abstract = TS && node.abstract;

  // The node's mapping goes on whichever of these is written first
  if (declare) writeWithMap(state, "declare ", CAT_OTHER, node.start, node.end, node);
  if (abstract) {
    if (declare) {
      write(state, "abstract ", CAT_OTHER);
    } else {
      writeWithMap(state, "abstract ", CAT_OTHER, node.start, node.end, node);
    }
  }
  if (declare || abstract) {
    writeIdent(state, "class");
  } else {
    writeWithMap(state, "class", CAT_IDENT, node.start, node.end, node);
  }

  if (node.id != null) {
    write(state, " ", CAT_OTHER);
    printIdentifier(node.id, state);
  }

  if (TS) printTypeParameters(node.typeParameters, state);

  if (node.superClass != null) {
    write(
      state,
      COMMENTS && endsWithLine(node.id?.comment?.trailing) ? "extends " : " extends ",
      CAT_OTHER,
    );
    const base = node.superClass;
    if (
      COMMENTS
      && base.type === "ParenthesizedExpression"
      && base.expression.type === "Identifier"
      && base.expression.comment
    ) {
      if (base.comment) printLeading(base.comment, state);
      printExpression(base.expression, state, PREC_POSTFIX, CTX_NONE);
      if (base.comment) printTrailing(base.comment.trailing, state);
    } else printExpression(base, state, PREC_POSTFIX, CTX_NONE);
    if (TS) printTypeArguments(node.superTypeArguments, state);
  }

  const { implements: implementsClauses } = node;
  if (TS && implementsClauses != null && implementsClauses.length > 0) {
    write(state, " implements ", CAT_OTHER);

    const { length } = implementsClauses;
    for (let i = 0; i < length; i++) {
      if (i > 0) write(state, ", ", CAT_OTHER);
      const clause = implementsClauses[i];
      if (COMMENTS && clause.comment) printLeading(clause.comment, state);
      printExpression(clause.expression, state, PREC_CALL, CTX_NONE);
      printTypeArguments(clause.typeArguments, state);
      if (COMMENTS && clause.comment) printTrailing(clause.comment.trailing, state);
    }
  }

  if (!COMMENTS || !endsWithLine(node.superClass?.comment?.trailing)) write(state, " ", CAT_OTHER);
  if (COMMENTS && node.body.comment) printLeading(node.body.comment, state);
  printClassBody(node.body, state);

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * Print a run of decorators separated by spaces, parenthesizing any whose expression needs it.
 *
 * @param decorators - Decorators
 * @param state - Printer state
 */
export function printDecorators(decorators: ESTree.Decorator[], state: State): void {
  const { length } = decorators;
  for (let i = 0; i < length; i++) {
    const decorator = decorators[i];

    if (COMMENTS && decorator.comment) printLeading(decorator.comment, state);
    writeWithMap(state, "@", CAT_OTHER, decorator.start, decorator.end, decorator);

    const { expression } = decorator;
    const wrap = decoratorNeedsWrap(expression);
    if (wrap) write(state, "(", CAT_OTHER);
    printExpression(expression, state, PREC_LOWEST, CTX_NONE);
    if (COMMENTS && decorator.comment?.trailing.length) {
      if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
      printTrailing(decorator.comment.trailing, state);
      if (!endsWithLine(decorator.comment.trailing)) write(state, " ", CAT_OTHER);
    } else write(state, wrap ? ") " : " ", CAT_OTHER);
  }
}

/**
 * Whether a decorator's expression has to be parenthesized.
 *
 * The grammar allows a chain of `.name` / `.#name` accesses starting from a name, optionally
 * followed by a single call, and nothing else - so `@a.b.#c()` needs no parentheses, but
 * `@(this.a)`, `@(a().b)`, `@(a()())`, and `@(a[b])` do.
 *
 * @param expr - Decorator's expression
 */
function decoratorNeedsWrap(expr: ESTree.Expression): boolean {
  // Access `.type` as few times as possible, as it's a megamorphic access
  let exprType = expr.type;
  if (exprType === "CallExpression") {
    debugAssert(expr.type === exprType);
    expr = expr.callee;
    exprType = expr.type;
  } else if (exprType === "ParenthesizedExpression") {
    debugAssert(expr.type === exprType);
    const innerType = withoutParens(expr.expression).type;
    return innerType !== "FunctionExpression" && innerType !== "ArrowFunctionExpression";
  }

  for (;;) {
    switch (exprType) {
      case "Identifier":
        return false;
      case "MemberExpression":
        debugAssert(expr.type === exprType);
        if (expr.computed) return true;
        expr = expr.object;
        exprType = expr.type;
        break;
      default:
        return true;
    }
  }
}

/**
 * Print the members of a class in braces, empty ones tight.
 *
 * @param node - Class body
 * @param state - Printer state
 */
function printClassBody(node: ESTree.ClassBody, state: State): void {
  const { body } = node;
  const { length } = body;
  if (length === 0) {
    writeWithMapNoLast(state, "{", node.start, node.end, node);
    if (COMMENTS && node.comment) printDangling(node.comment.dangling, state, false, false);
    writeWithMapEnd(state, "}", CAT_OTHER, node.start, node.end, node);
    return;
  }

  writeWithMap(state, "{\n", CAT_OTHER, node.start, node.end, node);

  state.indentLevel++;

  for (let i = 0; i < length; i++) {
    const element = body[i];
    if (COMMENTS && element.comment) {
      const beforeKey =
        element.type !== "StaticBlock" && element.comment.dangling.some(containsLineBreak);
      if (beforeKey) {
        printStandalone(element.comment.leading, state);
        printStandalone(element.comment.dangling, state);
      } else printStatementLeading(element.comment, state);
    }
    printIndent(state);
    switch (element.type) {
      case "MethodDefinition":
      /* IF TS */
      case "TSAbstractMethodDefinition":
        /* END_IF */
        printMethodDefinition(element, state);
        write(state, "\n", CAT_OTHER);
        break;
      case "PropertyDefinition":
      /* IF TS */
      case "TSAbstractPropertyDefinition":
        /* END_IF */
        printPropertyDefinition(element, state);
        write(state, ";\n", CAT_OTHER);
        break;
      case "StaticBlock":
        printStaticBlock(element, state);
        write(state, "\n", CAT_OTHER);
        break;
      case "AccessorProperty":
      /* IF TS */
      case "TSAbstractAccessorProperty":
        /* END_IF */
        printAccessorProperty(element, state);
        write(state, ";\n", CAT_OTHER);
        break;
      /* IF TS */
      case "TSIndexSignature":
        printTSIndexSignature(element, state);
        write(state, ";\n", CAT_OTHER);
        break;
      /* END_IF */
      default:
        throwUnknownNode(element, "class element");
    }
    if (COMMENTS && element.comment) printStandalone(element.comment.trailing, state);
  }
  if (COMMENTS && node.comment) printStandalone(node.comment.dangling, state);

  state.indentLevel--;

  printIndent(state);
  writeWithMapEnd(state, "}", CAT_OTHER, node.start, node.end, node);
}

/**
 * Print a method, including getters, setters, constructors and their modifiers.
 *
 * @param node - Method definition
 * @param state - Printer state
 */
function printMethodDefinition(node: MethodDefinitionNode, state: State): void {
  markMapStart(state, node.start, node.end, node);

  const { decorators } = node;
  if (decorators != null && decorators.length > 0) printDecorators(decorators, state);

  if (TS && node.accessibility != null) {
    printSpaceBeforeIdentifier(state);
    writeNoLast(state, node.accessibility);
    write(state, " ", CAT_OTHER);
  }

  if (TS && (node.type === "TSAbstractMethodDefinition" || node.abstract)) {
    printSpaceBeforeIdentifier(state);
    write(state, "abstract ", CAT_OTHER);
  }

  if (node.static) {
    printSpaceBeforeIdentifier(state);
    write(state, "static ", CAT_OTHER);
  }
  if (TS && node.override) {
    printSpaceBeforeIdentifier(state);
    write(state, "override ", CAT_OTHER);
  }

  const { kind } = node;
  if (kind === "get") {
    printSpaceBeforeIdentifier(state);
    write(state, "get ", CAT_OTHER);
  } else if (kind === "set") {
    printSpaceBeforeIdentifier(state);
    write(state, "set ", CAT_OTHER);
  }

  const func = node.value;
  if (func.async) {
    printSpaceBeforeIdentifier(state);
    write(state, "async ", CAT_OTHER);
  }
  if (COMMENTS && node.comment) printBeforeToken(node.comment.dangling, state);
  if (func.generator) {
    write(state, "*", CAT_OTHER);
    const first = COMMENTS && node.key.comment?.leading[0];
    if (!node.computed && first && first.type !== "Line") write(state, " ", CAT_OTHER);
  }

  if (node.computed) {
    write(state, "[", CAT_OTHER);
    typeAssertIs<ESTree.Expression>(node.key);
    printExpression(node.key, state, PREC_COMMA, CTX_NONE);
    write(state, "]", CAT_CLOSE_BRACKET);
  } else {
    printPropertyKey(node.key, state, true);
  }

  if (TS && node.optional) write(state, "?", CAT_QUESTION);

  if (TS) printTypeParameters(func.typeParameters, state);

  if (COMMENTS && func.comment) printTrailing(func.comment.leading, state);
  printParenParams(func.params, state, COMMENTS ? func.comment : undefined);

  if (TS && func.returnType != null) {
    printTypeAnnotation(func.returnType, state);
  }

  if (func.body != null) {
    write(state, " ", CAT_OTHER);
    printFunctionBody(func.body, state);
  } else {
    write(state, ";", CAT_OTHER);
  }
}

/**
 * Print a class field, with its modifiers and initializer.
 *
 * @param node - Property definition
 * @param state - Printer state
 */
function printPropertyDefinition(node: PropertyDefinitionNode, state: State): void {
  markMapStart(state, node.start, node.end, node);

  const { decorators } = node;
  if (decorators != null && decorators.length > 0) printDecorators(decorators, state);

  if (TS && node.declare) {
    printSpaceBeforeIdentifier(state);
    write(state, "declare ", CAT_OTHER);
  }

  if (TS && node.accessibility != null) {
    printSpaceBeforeIdentifier(state);
    writeNoLast(state, node.accessibility);
    write(state, " ", CAT_OTHER);
  }

  if (TS && (node.type === "TSAbstractPropertyDefinition" || node.abstract)) {
    printSpaceBeforeIdentifier(state);
    write(state, "abstract ", CAT_OTHER);
  }

  if (node.static) {
    printSpaceBeforeIdentifier(state);
    write(state, "static ", CAT_OTHER);
  }
  if (TS && node.override) {
    printSpaceBeforeIdentifier(state);
    write(state, "override ", CAT_OTHER);
  }
  if (TS && node.readonly) {
    printSpaceBeforeIdentifier(state);
    write(state, "readonly ", CAT_OTHER);
  }

  const groups =
    COMMENTS && node.comment?.dangling.length
      ? splitComments(node.comment.dangling, node.key.start, state)
      : null;
  if (COMMENTS && groups) printBefore(groups[0], state);
  if (node.computed) {
    write(state, "[", CAT_OTHER);
    typeAssertIs<ESTree.Expression>(node.key);
    printExpression(node.key, state, PREC_COMMA, CTX_NONE);
    write(state, "]", CAT_CLOSE_BRACKET);
  } else {
    printPropertyKey(node.key, state);
  }

  if (TS && node.optional) write(state, "?", CAT_QUESTION);
  if (TS && node.definite) write(state, "!", CAT_OP_UN_NOT);
  if (COMMENTS && groups) printTrailing(groups[1], state);

  if (TS && node.typeAnnotation != null) printTypeAnnotation(node.typeAnnotation, state);

  if (node.value != null) {
    write(state, " = ", CAT_OTHER);
    printExpression(node.value, state, PREC_COMMA, CTX_NONE);
  }
}

/**
 * Print a `static { … }` block.
 *
 * Its body has no directive prologue, unlike a function body, so a string statement at the top of
 * one needs no protection from being read back as a directive.
 *
 * @param node - Static block
 * @param state - Printer state
 */
function printStaticBlock(node: ESTree.StaticBlock, state: State): void {
  printSpaceBeforeIdentifier(state);

  writeWithMap(state, "static ", CAT_OTHER, node.start, node.end, node);

  const { body } = node;
  const { length } = body;
  if (length === 0 && (!COMMENTS || !node.comment?.dangling.length)) {
    writeWithMapNoLast(state, "{", node.start, node.end, node);
    writeWithMapEnd(state, "}", CAT_OTHER, node.start, node.end, node);
    return;
  }

  writeWithMap(state, "{\n", CAT_OTHER, node.start, node.end, node);

  state.indentLevel++;

  for (let i = 0; i < length; i++) {
    printStatement(body[i], state);
  }
  if (COMMENTS && node.comment) printStandalone(node.comment.dangling, state);

  state.indentLevel--;

  printIndent(state);
  writeWithMapEnd(state, "}", CAT_OTHER, node.start, node.end, node);
}

/**
 * Print an `accessor` field.
 *
 * @param node - Accessor property
 * @param state - Printer state
 */
function printAccessorProperty(node: AccessorPropertyNode, state: State): void {
  markMapStart(state, node.start, node.end, node);

  const { decorators } = node;
  if (decorators != null && decorators.length > 0) printDecorators(decorators, state);

  if (TS && node.accessibility != null) {
    printSpaceBeforeIdentifier(state);
    writeNoLast(state, node.accessibility);
    write(state, " ", CAT_OTHER);
  }

  if (TS && (node.type === "TSAbstractAccessorProperty" || node.abstract)) {
    printSpaceBeforeIdentifier(state);
    write(state, "abstract ", CAT_OTHER);
  }

  if (node.static) {
    printSpaceBeforeIdentifier(state);
    write(state, "static ", CAT_OTHER);
  }
  if (TS && node.override) {
    printSpaceBeforeIdentifier(state);
    write(state, "override ", CAT_OTHER);
  }

  printSpaceBeforeIdentifier(state);
  writeIdent(state, "accessor");

  if (node.computed) {
    write(state, " [", CAT_OTHER);
    typeAssertIs<ESTree.Expression>(node.key);
    printExpression(node.key, state, PREC_COMMA, CTX_NONE);
    write(state, "]", CAT_CLOSE_BRACKET);
  } else {
    write(state, " ", CAT_OTHER);
    printPropertyKey(node.key, state);
  }

  if (TS && node.definite) write(state, "!", CAT_OP_UN_NOT);
  if (TS && node.typeAnnotation != null) printTypeAnnotation(node.typeAnnotation, state);

  if (node.value != null) {
    write(state, " = ", CAT_OTHER);
    printExpression(node.value, state, PREC_COMMA, CTX_NONE);
  }
}
