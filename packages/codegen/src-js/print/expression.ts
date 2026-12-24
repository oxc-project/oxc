// Expressions.

import {
  getComments,
  containsLineBreak,
  isNoInline,
  printNoInline,
  printElision,
  hasPending,
  printAnnotation,
  printExpressionComments,
  RESTRICTED_WRAPPED,
  printBefore,
  printBeforeToken,
  endsWithLine,
  hasOuterComments,
  printLeading,
  printTrailing,
  printDangling,
  printArgumentEnd,
  printStandalone,
} from "./comments.ts";
import { typeAssertIs } from "../asserts.ts";
import { printAssignmentTarget } from "./assignment_target.ts";
import { printBinaryish } from "./binary.ts";
import { printPropertyKey } from "./binding_pattern.ts";
import {
  CAT_CLOSE_BRACKET,
  CAT_IDENT,
  CAT_INT_DIGIT,
  CAT_LT,
  CAT_QUESTION,
  CAT_OP_UN_NOT,
  CAT_OP_LT_THEN_UN_NOT,
  CAT_OTHER,
  CAT_START_OF_ARROW_EXPR,
  CAT_START_OF_STMT,
} from "./categories.ts";
import {
  debugAssertLastFresh,
  markMapEnd,
  markMapAfter,
  markMapAtStartOffset,
  markMapStart,
  write,
  writeIdent,
  writeNoLast,
  writeWithMap,
  writeWithMapEnd,
  writeWithMapNamed,
  writeWithMapNamedPrivate,
  writeWithMapNoLast,
} from "./write.ts";
import { printClass } from "./class.ts";
import {
  printFunction,
  printFunctionBody,
  printParenParams,
  printParenParamsArrow,
} from "./function.ts";
import { printSpaceBeforeIdentifier, printSpaceBeforeOperator } from "./space.ts";
import { printIndent } from "./indent.ts";
import { printJSXElement, printJSXFragment } from "./jsx.ts";
import { printLiteral } from "./literal.ts";
import {
  CTX_FORBID_CALL,
  CTX_FORBID_IN,
  CTX_NONE,
  PADDED_ASSIGN_OPERATORS,
  unaryOperatorCode,
  updateOperatorCode,
} from "./operators.ts";
import { isLetIdentifier, withoutParens } from "./parens.ts";
import {
  PREC_ASSIGN,
  PREC_CALL,
  PREC_COMMA,
  PREC_COMPARE,
  PREC_CONDITIONAL,
  PREC_EXPONENTIATION,
  PREC_LOWEST,
  PREC_NEW,
  PREC_POSTFIX,
  PREC_PREFIX,
  PREC_YIELD,
} from "./precedence.ts";
import { escapeScriptCloseTag } from "./string.ts";
import {
  printTSAsOrSatisfiesExpression,
  printTSPostfixOperand,
  printTSTypeAssertion,
  printTypeAnnotation,
  printTypeArguments,
  printTypeParameters,
} from "./typescript.ts";
import { throwUnknownNode } from "./types.ts";

import type { State } from "../state.ts";
import type { UnhandledNodes } from "./types.ts";
import type * as ESTree from "../../../../npm/oxc-types/types.d.ts";

/**
 * Dispatch point for expressions. The switch writes the one-token constructs inline
 * and hands everything else to the printer for that node type, throwing on a type it does not know.
 *
 * Parens are not preserved from the input - every printer re-derives its own from `precedence`,
 * so a `ParenthesizedExpression` mostly prints straight through.
 *
 * @param node - Expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in.
 *   A printer compares its own precedence against it and parenthesizes itself when it would otherwise bind too loosely.
 * @param ctx - `CTX_FORBID_IN` / `CTX_FORBID_CALL` flags describing the enclosing position, so that an `in` operator
 *   inside a `for` head, or a call under a `new`, knows to parenthesize itself.
 *
 * Also prints a `SpreadElement` in an argument list or array, though it is not an expression.
 * An argument or array element can be any expression, so reading its `type` is a megamorphic load.
 * Dispatching spreads here too means the caller doesn't read it a second time to check for a spread.
 */
export function printExpression(
  node: ESTree.Expression | ESTree.SpreadElement,
  state: State,
  precedence: number,
  ctx: number,
  argumentList = false,
): void {
  if (COMMENTS && node.comment) {
    printCommentedExpression(node, state, precedence, ctx, argumentList);
  } else printExpressionInner(node, state, precedence, ctx);
}

// Callers that already handled this node's comments can dispatch directly.
// Child expressions still go through printExpression, including in mixed ASTs.
export function printExpressionInner(
  node: ESTree.Expression | ESTree.SpreadElement,
  state: State,
  precedence: number,
  ctx: number,
  wrapAnnotation = false,
): void {
  // Arms are ordered roughly in order of most common nodes.
  // V8 turns this into (essentially) as chain of `if ... else if ... else if...`,
  // so making common nodes short-circuit early is a large perf boost.
  switch (node.type) {
    case "Identifier":
      printSpaceBeforeIdentifier(state);
      writeWithMapNamed(state, node.name, node.start, node.end, node);
      break;
    case "MemberExpression":
      printMemberExpression(node, state, ctx);
      break;
    case "CallExpression":
      printCallExpression(node, state, precedence, ctx);
      break;
    case "Literal":
      printLiteral(node, state, precedence, ctx);
      break;
    case "BinaryExpression": {
      // `node.left` can be any expression, so reading its `type` is a megamorphic load.
      // Read it once here, for both the private-in check and `printBinaryish`.
      const leftType = node.left.type;
      if (leftType === "PrivateIdentifier") {
        typeAssertIs<ESTree.PrivateInExpression>(node);
        printPrivateInExpression(node, state, precedence, ctx);
      } else {
        typeAssertIs<ESTree.BinaryExpression>(node);
        printBinaryish(node, state, precedence, ctx, leftType);
      }
      break;
    }
    case "LogicalExpression":
      // The left operand of a logical expression can't be a private name, so no private-in check
      printBinaryish(node, state, precedence, ctx, node.left.type);
      break;
    case "ObjectExpression":
      printObjectExpression(node, state);
      break;
    case "ArrayExpression":
      printArrayExpression(node, state);
      break;
    case "AssignmentExpression":
      printAssignmentExpression(node, state, precedence, ctx);
      break;
    case "UpdateExpression":
      printUpdateExpression(node, state, precedence, ctx);
      break;
    case "UnaryExpression":
      printUnaryExpression(node, state, precedence, ctx);
      break;
    case "ConditionalExpression":
      printConditionalExpression(node, state, precedence, ctx);
      break;
    case "SequenceExpression":
      printSequenceExpression(node, state, precedence, ctx);
      break;
    case "ArrowFunctionExpression":
      printArrowFunctionExpression(node, state, precedence, ctx);
      break;
    case "FunctionExpression":
      printFunction(node, state);
      break;
    case "ThisExpression":
      printSpaceBeforeIdentifier(state);
      writeWithMap(state, "this", CAT_IDENT, node.start, node.end, node);
      break;
    case "Super":
      printSpaceBeforeIdentifier(state);
      writeWithMap(state, "super", CAT_IDENT, node.start, node.end, node);
      break;
    case "NewExpression":
      printNewExpression(node, state, precedence);
      break;
    case "TemplateLiteral":
      printTemplateLiteral(node, state);
      break;
    case "TaggedTemplateExpression":
      markMapStart(state, node.start, node.end, node);
      printOperand(node.tag, state, PREC_POSTFIX, ctx & CTX_FORBID_CALL);
      if (TS) printTypeArguments(node.typeArguments, state);
      if (COMMENTS && node.quasi.comment) printTrailing(node.quasi.comment.leading, state);
      printTemplateLiteral(node.quasi, state);
      break;
    case "ClassExpression":
      printClass(node, state);
      break;
    case "AwaitExpression":
      printAwaitExpression(node, state, precedence, ctx);
      break;
    case "YieldExpression":
      printYieldExpression(node, state, precedence, ctx);
      break;
    case "ImportExpression":
      printImportExpression(node, state, precedence, ctx);
      break;
    case "MetaProperty":
      printSpaceBeforeIdentifier(state);
      writeWithMapNoLast(state, node.meta.name, node.start, node.end, node);
      writeNoLast(state, ".");
      if (COMMENTS && node.comment) printBefore(node.comment.dangling, state);
      writeIdent(state, node.property.name);
      break;
    case "ChainExpression":
      printChainExpression(node, state, precedence, ctx);
      break;
    case "ParenthesizedExpression": {
      // Parens around function/arrow expressions are preserved (Oxc `pife`)
      const { expression } = node;
      const inner = withoutParens(expression);
      if (inner.type === "FunctionExpression" || inner.type === "ArrowFunctionExpression") {
        let wrappers: ESTree.ParenthesizedExpression[] | undefined;
        let wrapper = expression;
        while ((COMMENTS || SOURCEMAPS) && wrapper.type === "ParenthesizedExpression") {
          if (COMMENTS && wrapper.comment) printLeading(wrapper.comment, state);
          if (
            (SOURCEMAPS && precedence === PREC_POSTFIX)
            || (COMMENTS && wrapper.comment?.trailing.length)
          ) {
            (wrappers ??= []).push(wrapper);
          }
          wrapper = wrapper.expression;
        }
        const annotations = COMMENTS && getComments(inner, state)?.annotations;
        if (annotations) printAnnotation(annotations, state);
        write(state, "(", CAT_OTHER);
        printExpression(inner, state, PREC_LOWEST, CTX_NONE);
        write(state, ")", CAT_CLOSE_BRACKET);
        if (SOURCEMAPS && precedence === PREC_POSTFIX) {
          markMapAfter(state, inner.start, inner.end, inner);
        }
        if (wrappers) {
          for (let index = wrappers.length - 1; index >= 0; index--) {
            const wrapper = wrappers[index];
            if (SOURCEMAPS && precedence === PREC_POSTFIX) {
              markMapAfter(state, wrapper.start, wrapper.end, wrapper);
            }
            if (COMMENTS && wrapper.comment) printTrailing(wrapper.comment.trailing, state);
          }
        }
      } else {
        const wrap =
          COMMENTS
          && expression.comment
          && (hasOperandLeading(expression, state)
            || hasPending(expression.comment.trailing, state));
        if (wrap) write(state, "(", CAT_OTHER);
        printExpression(expression, state, wrap ? PREC_LOWEST : precedence, wrap ? CTX_NONE : ctx);
        if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
      }
      break;
    }
    case "JSXElement":
      printJSXElement(node, state);
      break;
    case "JSXFragment":
      printJSXFragment(node, state);
      break;
    case "SpreadElement":
      writeWithMap(state, "...", CAT_OTHER, node.start, node.end, node);
      printValue(node.argument, COMMENTS ? node.comment : undefined, state, precedence, ctx);
      break;
    /* IF TS */
    case "TSAsExpression":
    case "TSSatisfiesExpression":
      printTSAsOrSatisfiesExpression(node, state, precedence, ctx);
      break;
    case "TSNonNullExpression": {
      printTSPostfixOperand(node, state, PREC_POSTFIX, ctx);
      write(state, "!", CAT_OP_UN_NOT);
      break;
    }
    case "TSInstantiationExpression": {
      const wrap = precedence > PREC_CONDITIONAL;
      if (wrap) write(state, "(", CAT_OTHER);
      printTSPostfixOperand(node, state, PREC_POSTFIX, ctx);
      printTypeArguments(node.typeArguments, state);
      if (COMMENTS && wrap && node.comment) printTrailing(node.comment.trailing, state);
      if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
      break;
    }
    case "TSTypeAssertion":
      printTSTypeAssertion(node, state, precedence, ctx);
      break;
    /* END_IF */
    case "V8IntrinsicExpression":
      printV8IntrinsicExpression(node, state, precedence, ctx);
      break;
    default:
      throwUnknownNode(
        node as Exclude<
          UnhandledNodes<typeof node, typeof node.type>,
          // Declarations, which are never expressions
          | (ESTree.Function & { type: "FunctionDeclaration" })
          | (ESTree.Function & { type: "TSDeclareFunction" })
          | (ESTree.Class & { type: "ClassDeclaration" })
          // A method's `value` when it has no body, which methods print themselves without coming here
          | (ESTree.Function & { type: "TSEmptyBodyFunctionExpression" })
        >,
        "expression",
      );
  }

  if (COMMENTS && wrapAnnotation) write(state, ")", CAT_CLOSE_BRACKET);

  // Rust adds an exclusive-end mapping after a postfix operand which ended in `)` or `]`,
  // so the punctuation of a following call/member/tag chain resolves to the operand,
  // rather than one character to its left
  debugAssertLastFresh(state);
  if (SOURCEMAPS && precedence === PREC_POSTFIX && state.last === CAT_CLOSE_BRACKET) {
    markMapAfter(state, node.start, node.end, node);
  }
}

function printCommentedExpression(
  node: ESTree.Expression | ESTree.SpreadElement,
  state: State,
  precedence: number,
  ctx: number,
  argumentList: boolean,
): void {
  let wrapAnnotation = false;
  const comments = getComments(node, state)!;
  if (isNoInline(comments.leading)) printNoInline(comments.leading, state);
  const { annotations } = comments;
  if (annotations && (node.type === "CallExpression" || node.type === "NewExpression")) {
    wrapAnnotation = precedence >= PREC_POSTFIX || annotations.some(containsLineBreak);
    if (wrapAnnotation) {
      if (state.restrictedStart !== state.spilledOutputLength + state.output.length) {
        printBefore(comments.leading, state);
      }
      write(state, "(", CAT_OTHER);
    }
  }
  // Rust maps a pure call at the start of the annotation, or just inside
  // the opening paren when the call needs wrapping.
  if (!wrapAnnotation) printLeading(comments, state);
  if (annotations && node.type === "CallExpression") {
    markMapStart(state, node.start, node.end, node);
  }
  if (wrapAnnotation) printLeading(comments, state);
  if (annotations) printAnnotation(annotations, state);
  printExpressionInner(node, state, precedence, ctx, wrapAnnotation);
  if (!argumentList) printTrailing(comments.trailing, state);
}

// Like Rust's `print_chain_operand`, handle common callees and member bases here.
function printChainOperand(node: ESTree.Expression, state: State, ctx: number): void {
  switch (node.type) {
    case "Identifier":
      if (COMMENTS && node.comment) break;
      printSpaceBeforeIdentifier(state);
      writeWithMapNamed(state, node.name, node.start, node.end, node);
      return;
    case "MemberExpression":
      // Computed members need printExpression's end mapping after the closing bracket.
      if ((COMMENTS && node.comment) || (SOURCEMAPS && node.computed)) break;
      printMemberExpression(node, state, ctx);
      return;
    case "ThisExpression":
      if (COMMENTS && node.comment) break;
      printSpaceBeforeIdentifier(state);
      writeWithMap(state, "this", CAT_IDENT, node.start, node.end, node);
      return;
  }
  printOperand(node, state, PREC_POSTFIX, ctx);
}

/**
 * The object is printed at `PREC_POSTFIX` and only `CTX_FORBID_CALL` is carried into it, so a member chain
 * beneath a `new` keeps that restriction while a computed property, printed from `PREC_LOWEST`, starts clean.
 *
 * Two shapes need more than precedence to stay valid:
 * 1. A bare `let` as the object.
 * 2. Member access straight onto an integer literal.
 *
 * @param node - Member expression
 * @param state - Printer state
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
export function printMemberExpression(
  node: ESTree.MemberExpression,
  state: State,
  ctx: number,
): void {
  const { object } = node;
  if (node.computed) {
    const wrap = isLetIdentifier(object, object.type);

    if (wrap) write(state, "(", CAT_OTHER);
    printChainOperand(object, state, ctx & CTX_FORBID_CALL);
    if (wrap) write(state, ")", CAT_CLOSE_BRACKET);

    if (node.optional) write(state, "?.", CAT_OTHER);
    if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);
    write(state, "[", CAT_OTHER);
    printExpression(node.property, state, PREC_LOWEST, CTX_NONE);
    write(state, "]", CAT_CLOSE_BRACKET);
  } else {
    printChainOperand(object, state, ctx & CTX_FORBID_CALL);
    if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);

    debugAssertLastFresh(state);
    write(
      state,
      node.optional
        ? "?."
        : // `0.toExponential()` is invalid. Add a space before the dot -> `0 .toExponential()`.
          state.last === CAT_INT_DIGIT
          ? " ."
          : ".",
      CAT_OTHER,
    );

    const { property } = node;
    if (COMMENTS && property.comment) printLeading(property.comment, state);
    if (property.type === "PrivateIdentifier") {
      writeWithMapNamedPrivate(state, property.name, property.start, property.end, property);
    } else {
      writeWithMapNamed(state, property.name, property.start, property.end, property);
    }
    if (COMMENTS && property.comment) printTrailing(property.comment.trailing, state);
  }
}

/**
 * A call parenthesizes itself from `PREC_NEW` upwards, or whenever `CTX_FORBID_CALL` is set,
 * both of which mean an unparenthesized argument list would be read as belonging to an enclosing `new`.
 *
 * Writing that paren also re-marks the start of a statement or of an `export default`,
 * so the callee inside the parens is still read as the leftmost token of the construct.
 *
 * @param node - Call expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printCallExpression(
  node: ESTree.CallExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_NEW || (ctx & CTX_FORBID_CALL) !== 0;

  if (wrap) {
    // The mark read below is the one from before the paren, so it is checked here -
    // `writeNoLast` marks `last` stale in between, and the last line clears that again
    debugAssertLastFresh(state);

    // A statement or an `export default` mark is left intact.
    // A concise arrow body's mark is deliberately left to die at the paren, as `oxc_codegen` does.
    writeNoLast(state, "(");

    // `CAT_START_OF_STMT` or `CAT_START_OF_DEFAULT_EXPORT`, which are adjacent - see `categories.ts`
    if ((state.last | 1) !== CAT_START_OF_STMT) state.last = CAT_OTHER;
    if (DEBUG) state.lastIsStale = false;
  }

  printChainOperand(node.callee, state, CTX_NONE);

  if (node.optional) {
    write(state, "?.", CAT_OTHER);
    if (
      COMMENTS
      && node.comment
      && node.arguments.length
      && node.comment.dangling[0]?.end <= node.arguments[0].start
    ) {
      printTrailing(node.comment.dangling, state);
    }
  }

  if (TS) printTypeArguments(node.typeArguments, state);

  printArguments(node, node.arguments, state);

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

// Dropping parens can attach a NOINLINE for a call to the preceding argument.
function nextCallAnnotation(
  args: ESTree.Argument[],
  index: number,
): ESTree.NodeComment[] | undefined {
  const trailing = args[index].comment?.trailing;
  if (trailing?.length && args[index + 1]?.type === "CallExpression" && isNoInline(trailing)) {
    return trailing;
  }
}

type ArgumentListOwner =
  | ESTree.CallExpression
  | ESTree.NewExpression
  | ESTree.V8IntrinsicExpression
  | ESTree.ImportExpression;

/**
 * The argument list shared by `printCallExpression` and `printNewExpression`.
 *
 * Arguments print at `PREC_COMMA`, so a sequence expression parenthesizes itself instead of reading as more arguments.
 *
 * @param node - Call, `new` expression or V8 runtime call the arguments belong to, which the closing `)` is mapped to
 * @param args - Arguments
 * @param state - Printer state
 */
function printArguments(node: ArgumentListOwner, args: ESTree.Argument[], state: State): void {
  write(state, "(", CAT_OTHER);

  const { length } = args;
  const dangling = COMMENTS ? node.comment?.dangling : undefined;
  let multiline =
    COMMENTS && !!dangling?.length && !isNoInline(dangling) && hasPending(dangling, state);
  if (COMMENTS && !multiline && node.comment !== undefined) {
    for (let i = 0; i < length; i++) {
      const arg = args[i];
      if (!arg.comment) continue;
      if (
        (hasPending(getComments(arg, state)?.leading, state) && !isNoInline(arg.comment.leading))
        || (arg.comment.trailing.length && !nextCallAnnotation(args, i))
      ) {
        multiline = true;
        break;
      }
    }
  }

  if (COMMENTS && (multiline || dangling?.length)) {
    printCommentedArguments(node, args, state, multiline, 0);
  } else {
    for (let i = 0; i < length; i++) {
      const arg = args[i];
      // An inline annotation can apply to the next argument. Hand off the
      // rest of the list so it stays on the correct side of the comma.
      if (COMMENTS && arg.comment) {
        printCommentedArguments(node, args, state, false, i);
        break;
      }
      if (i > 0) write(state, ", ", CAT_OTHER);
      const { type } = arg;
      // Neither form needs the destructuring check. The `(` or `, ` already separates identifiers.
      if (type === "Identifier") {
        writeWithMapNamed(state, arg.name, arg.start, arg.end, arg);
        continue;
      }
      if (type === "Literal") {
        printLiteral(arg, state, PREC_COMMA, CTX_NONE);
        continue;
      }
      printExpressionInner(arg, state, argumentPrecedence(arg), CTX_NONE);
    }
  }
  if (node.type === "ImportExpression") write(state, ")", CAT_CLOSE_BRACKET);
  else writeWithMapEnd(state, ")", CAT_CLOSE_BRACKET, node.start, node.end, node);
}

function printCommentedArguments(
  node: ArgumentListOwner,
  args: ESTree.Argument[],
  state: State,
  multiline: boolean,
  start: number,
): void {
  const { length } = args;
  if (multiline) {
    state.indentLevel++;
    write(state, "\n", CAT_OTHER);
  }
  let noInline: ESTree.NodeComment[] | undefined;
  for (let i = start; i < length; i++) {
    if (multiline) {
      const leading = getComments(args[i], state)?.leading;
      if (!isNoInline(leading)) printStandalone(leading, state);
      printIndent(state);
    } else if (i > 0) write(state, ", ", CAT_OTHER);

    if (noInline) printNoInline(noInline, state);
    const arg = args[i];
    noInline = arg.comment ? nextCallAnnotation(args, i) : undefined;
    if (
      node.comment
      && isNoInline(node.comment.dangling)
      && node.comment.dangling[0].end <= arg.start
    ) {
      printNoInline(node.comment.dangling, state);
    }
    const wrapAs =
      TS
      && multiline
      && i === length - 1
      && !!(arg.comment?.trailing.length || node.comment?.dangling.length);
    printExpression(arg, state, argumentPrecedence(arg, wrapAs), CTX_NONE, multiline || !!noInline);
    if (multiline) {
      printArgumentEnd(noInline ? undefined : arg.comment?.trailing, state, i === length - 1);
    }
  }
  if (multiline) {
    printStandalone(node.comment?.dangling, state);
    state.indentLevel--;
    printIndent(state);
  }
}

function argumentPrecedence(arg: ESTree.Argument, wrapAs = false): number {
  let inner = arg.type === "SpreadElement" ? arg.argument : arg;
  while (true) {
    if (inner.type === "ParenthesizedExpression") inner = inner.expression;
    else if (inner.type === "YieldExpression" && inner.argument) inner = inner.argument;
    else break;
  }
  if (TS && wrapAs && inner.type === "TSAsExpression") return PREC_COMPARE;
  const destructuring =
    inner.type === "AssignmentExpression"
    && (inner.left.type === "ArrayPattern" || inner.left.type === "ObjectPattern");
  return destructuring ? PREC_ASSIGN : PREC_COMMA;
}

/**
 * `#field in obj`, which arrives as a `BinaryExpression` with a `PrivateIdentifier` on the left
 * rather than as a node type of its own - hence the extra test in `printExpression`.
 *
 * It sits at the `in` operator's own level, so it wraps from `PREC_COMPARE` upwards. The right
 * operand also prints at `PREC_COMPARE`, preserving parentheses around relational and
 * lower-precedence expressions, with `CTX_FORBID_IN` set.
 *
 * @param node - Private-in expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - Context flags, including whether `in` is forbidden in a `for` initializer
 */
function printPrivateInExpression(
  node: ESTree.PrivateInExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_COMPARE || (ctx & CTX_FORBID_IN) !== 0;
  if (wrap) write(state, "(", CAT_OTHER);

  markMapStart(state, node.start, node.end, node);
  writeWithMapNamedPrivate(state, node.left.name, node.left.start, node.left.end, node.left);
  if (COMMENTS && node.left.comment) printTrailing(node.left.comment.trailing, state);
  write(state, " in ", CAT_OTHER);
  printExpression(node.right, state, PREC_COMPARE, CTX_FORBID_IN);

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * An object literal parenthesizes itself when it starts a statement or a concise arrow body,
 * where a leading `{` would otherwise be read as a block.
 *
 * Layout follows the property count alone - two or more break across lines, exactly one prints
 * inside spaces on a single line, and none gives `{}`.
 *
 * @param node - Object expression
 * @param state - Printer state
 */
function printObjectExpression(node: ESTree.ObjectExpression, state: State): void {
  debugAssertLastFresh(state);
  // `CAT_START_OF_STMT` or `CAT_START_OF_ARROW_EXPR`, which are adjacent - see `categories.ts`
  const wrap = ((state.last - 1) | 1) === CAT_START_OF_STMT;

  if (wrap) write(state, "(", CAT_OTHER);

  const { properties } = node;
  const { length } = properties;
  const isMultiLine = length > 1;

  writeWithMap(state, "{", CAT_OTHER, node.start, node.end, node);

  if (isMultiLine) {
    state.indentLevel++;

    for (let i = 0; i < length; i++) {
      write(state, i > 0 ? ",\n" : "\n", CAT_OTHER);
      printIndent(state);
      const property = properties[i];
      if (COMMENTS && property.comment) printLeading(property.comment, state, true);
      printObjectProperty(property, state);
      if (COMMENTS && property.comment) printTrailing(property.comment.trailing, state);
    }

    if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);
    write(state, "\n", CAT_OTHER);
    state.indentLevel--;
    printIndent(state);
  } else if (length === 1) {
    write(state, " ", CAT_OTHER);
    const property = properties[0];
    if (COMMENTS && property.comment) printLeading(property.comment, state, false, false);
    printObjectProperty(property, state);
    if (COMMENTS && property.comment) printTrailing(property.comment.trailing, state);
    if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);
    if (
      !COMMENTS
      || (!endsWithLine(property.comment?.trailing) && !endsWithLine(node.comment?.dangling))
    ) {
      write(state, " ", CAT_OTHER);
    }
  }

  markMapEnd(state, node.start, node.end, node);
  if (COMMENTS && node.comment) printDangling(node.comment.dangling, state);
  write(state, "}", CAT_OTHER);

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * One entry of an object literal - a spread, a method or accessor, or a plain `key: value` pair.
 *
 * Shorthand and computed-ness are both worked out here rather than taken from the AST,
 * so the output stays valid however a transform left those flags.
 *
 * @param node - Object property or spread element
 * @param state - Printer state
 */
function printObjectProperty(node: ESTree.ObjectPropertyKind, state: State): void {
  if (node.type === "SpreadElement") {
    writeWithMap(state, "...", CAT_OTHER, node.start, node.end, node);
    printExpression(node.argument, state, PREC_COMMA, CTX_NONE);
    return;
  }

  const { key, value } = node;
  const valueType = value.type;
  if (valueType === "FunctionExpression" || (TS && valueType === "TSEmptyBodyFunctionExpression")) {
    markMapStart(state, node.start, node.end, node);

    const { kind } = node;
    const isGetter = kind === "get";
    const isAccessor = isGetter || kind === "set";
    if (isAccessor) write(state, isGetter ? "get " : "set ", CAT_OTHER);

    if (node.method || isAccessor) {
      if (value.async) {
        printSpaceBeforeIdentifier(state);
        write(state, "async ", CAT_OTHER);
      }
      if (value.generator) write(state, "*", CAT_OTHER);
      if (COMMENTS && node.comment) printBeforeToken(node.comment.dangling, state);

      if (node.computed) {
        write(state, "[", CAT_OTHER);
        typeAssertIs<ESTree.Expression>(key);
        printExpression(key, state, PREC_COMMA, CTX_NONE);
        write(state, "]", CAT_CLOSE_BRACKET);
      } else {
        printPropertyKey(key, state, true);
      }

      if (TS) printTypeParameters(value.typeParameters, state);

      if (COMMENTS && value.comment) printTrailing(value.comment.leading, state);
      printParenParams(value.params, state, COMMENTS ? value.comment : undefined);

      if (TS && value.returnType != null) printTypeAnnotation(value.returnType, state);

      if (value.body != null) {
        write(state, " ", CAT_OTHER);
        printFunctionBody(value.body, state);
      }

      return;
    }
  }

  // Shorthand is re-derived from names (matching Oxc), except `__proto__`
  // which keeps its flag (`{ __proto__ }` and `{ __proto__: x }` differ).
  let shorthand = false;
  // The identifier a name-derived shorthand prints, which is known here without asking
  // the expression printer what it is.
  // A `__proto__` shorthand leaves this null, since its flag says nothing about the value it carries.
  let shorthandIdentifier: ESTree.IdentifierReference | null = null;
  let { computed } = node;
  if (!computed) {
    const keyType = key.type;
    if (keyType === "Identifier") {
      const keyName = key.name;
      if (keyName === "__proto__") {
        shorthand = node.shorthand === true;
      } else {
        // Unwrap any parens, starting from the `type` already read
        let inner = value,
          innerType = valueType;
        while (innerType === "ParenthesizedExpression") {
          inner = (inner as ESTree.ParenthesizedExpression).expression;
          if (COMMENTS && hasOuterComments(inner)) break;
          innerType = inner.type;
        }

        if (innerType === "Identifier") {
          typeAssertIs<ESTree.IdentifierReference>(inner);
          if (inner.name === keyName) {
            shorthand = true;
            shorthandIdentifier = inner;
          }
        }
      }
    } else if (
      keyType === "Literal"
      && typeof key.value === "number"
      && (key.value < 0 || Object.is(key.value, -0) || Number.isNaN(key.value))
    ) {
      // `{ -1: 0 }` must print as `{ [-1]: 0 }`
      computed = true;
    }
  }

  if (
    shorthand
    && (!COMMENTS
      || (!node.comment?.dangling.length && !hasOuterComments(key) && !hasOuterComments(value)))
  ) {
    if (shorthandIdentifier !== null) {
      printSpaceBeforeIdentifier(state);
      writeWithMapNamed(
        state,
        shorthandIdentifier.name,
        shorthandIdentifier.start,
        shorthandIdentifier.end,
        shorthandIdentifier,
      );
    } else {
      // `__proto__` shorthand, whose value can be anything. Print through any parens around it.
      printExpression(withoutParens(value), state, PREC_COMMA, CTX_NONE);
    }
  } else {
    if (computed) {
      write(state, "[", CAT_OTHER);
      typeAssertIs<ESTree.Expression>(key);
      printExpression(key, state, PREC_COMMA, CTX_NONE);
      write(state, "]", CAT_CLOSE_BRACKET);
    } else {
      printPropertyKey(key, state);
    }

    const beforeValue =
      COMMENTS
      && node.comment?.dangling.some(
        (comment) => comment.value.startsWith("*") && comment.value.includes("@type"),
      );
    if (COMMENTS && node.comment && !beforeValue) printTrailing(node.comment.dangling, state);
    if (COMMENTS && value.comment !== undefined && !beforeValue) {
      write(state, ":", CAT_OTHER);
      printExpressionComments(value, state, undefined, true);
    } else write(state, ": ", CAT_OTHER);
    if (beforeValue) printValue(value, node.comment, state, PREC_COMMA, CTX_NONE);
    else printExpression(value, state, PREC_COMMA, CTX_NONE);
  }
}

/**
 * Arrays break across lines from three elements upwards, where objects break from two.
 *
 * Holes print as nothing between the commas, and a hole in final position needs one further comma
 * written after it, since `[a,]` holds one element and `[a,,]` holds two.
 *
 * @param node - Array expression
 * @param state - Printer state
 */
function printArrayExpression(node: ESTree.ArrayExpression, state: State): void {
  writeWithMap(state, "[", CAT_OTHER, node.start, node.end, node);

  const { elements } = node,
    { length } = elements;

  if (length === 0) {
    markMapEnd(state, node.start, node.end, node);
    if (COMMENTS && node.comment) printDangling(node.comment.dangling, state);
    write(state, "]", CAT_CLOSE_BRACKET);
    return;
  }
  const dangling = COMMENTS ? node.comment?.dangling : undefined;
  let commentIndex = 0;
  if (length > 2) {
    // 3 or more elements, each on its own line
    state.indentLevel++;
    writeNoLast(state, "\n");
    printIndent(state);

    // `printExpression` prints a spread too
    const firstElement = elements[0];
    if (firstElement !== null) printArrayElement(firstElement, state, true);
    else if (COMMENTS && dangling?.length) {
      commentIndex = printElision(dangling, commentIndex, elements[1], state, true);
    }

    for (let i = 1; i < length; i++) {
      // Indent level is at least 1, so `printIndent` always writes, which refreshes `last`
      writeNoLast(state, ",\n");
      printIndent(state);

      const element = elements[i];
      if (element !== null) printArrayElement(element, state, true);
      else if (COMMENTS && dangling?.length) {
        commentIndex = printElision(dangling, commentIndex, elements[i + 1], state, true);
      }
    }

    // A trailing hole needs a comma after it.
    // The last element is read again here, rather than kept from the loop,
    // because keeping it would spill it to the stack on every turn of the loop.
    if (elements[length - 1] === null) writeNoLast(state, ",");
    if (COMMENTS && dangling) printTrailing(dangling, state, true, commentIndex);
    writeNoLast(state, "\n");
    state.indentLevel--;
    printIndent(state);
  } else if (length !== 0) {
    // 1 or 2 elements, on one line
    const firstElement = elements[0];
    if (firstElement !== null) printArrayElement(firstElement, state, false);
    else if (COMMENTS && dangling?.length) {
      commentIndex = printElision(dangling, commentIndex, elements[1], state, false);
    }

    if (length === 2) {
      write(state, ", ", CAT_OTHER);

      const secondElement = elements[1];
      if (secondElement !== null) printArrayElement(secondElement, state, false);
      else if (COMMENTS && dangling?.length) {
        commentIndex = printElision(dangling, commentIndex, undefined, state, false);
      }
    }

    // A trailing hole needs a comma after it
    if (elements[length - 1] === null) writeNoLast(state, ",");
    if (COMMENTS && dangling) printTrailing(dangling, state, true, commentIndex);
  }
  writeWithMapEnd(state, "]", CAT_CLOSE_BRACKET, node.start, node.end, node);
}

/**
 * Wraps from `PREC_ASSIGN` upwards. An object destructuring target forces parens as well at the start of
 * a statement or a concise arrow body, where the leading `{` would be read as a block.
 *
 * @param node - Assignment expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - Handed to the right operand unchanged, so a `for` head's `CTX_FORBID_IN`
 *   still reaches an `in` operator there.
 */
function printAssignmentExpression(
  node: ESTree.AssignmentExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const { left } = node;

  let wrap = precedence >= PREC_ASSIGN;
  if (!wrap && left.type === "ObjectPattern") {
    debugAssertLastFresh(state);
    // `CAT_START_OF_STMT` or `CAT_START_OF_ARROW_EXPR`, which are adjacent - see `categories.ts`
    wrap = ((state.last - 1) | 1) === CAT_START_OF_STMT;
  }

  if (wrap) write(state, "(", CAT_OTHER);

  markMapStart(state, node.start, node.end, node);

  const wrapLeft =
    COMMENTS
    && !!left.comment?.leading.length
    && (left.type === "Identifier" || left.type === "MemberExpression");
  if (wrapLeft) write(state, "(", CAT_OTHER);
  printAssignmentTarget(left, state);
  if (wrapLeft) write(state, ")", CAT_CLOSE_BRACKET);
  const operator = PADDED_ASSIGN_OPERATORS[node.operator];
  write(
    state,
    COMMENTS && !wrapLeft && endsWithLine(left.comment?.trailing) ? operator.trimStart() : operator,
    CAT_OTHER,
  );
  printValue(node.right, COMMENTS ? node.comment : undefined, state, PREC_COMMA, ctx);

  if (wrap) {
    if (COMMENTS && node.comment) printTrailing(node.comment.trailing, state);
    write(state, ")", CAT_CLOSE_BRACKET);
  }
}

/**
 * Which precedence decides the parens depends on `node.prefix` - a prefix `++`/`--` binds at `PREC_PREFIX`,
 * a postfix one at `PREC_POSTFIX`.
 *
 * The operator's own category is recorded as it is written, which is how an adjacent `+` or `-`
 * knows to leave a space rather than glue into `---x`.
 *
 * @param node - Update expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printUpdateExpression(
  node: ESTree.UpdateExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const selfPrecedence = node.prefix ? PREC_PREFIX : PREC_POSTFIX;
  const wrap = precedence >= selfPrecedence;
  if (wrap) write(state, "(", CAT_OTHER);

  const operatorCode = updateOperatorCode(node.operator);
  const wrapTarget =
    COMMENTS && (hasOuterComments(node.argument) || !!node.comment?.dangling.length);

  if (node.prefix) {
    printSpaceBeforeOperator(state, operatorCode);
    writeWithMap(state, node.operator, operatorCode, node.start, node.end, node);
    if (COMMENTS && node.comment) printBefore(node.comment.dangling, state);
    if (wrapTarget) write(state, "(", CAT_OTHER);
    printExpression(node.argument, state, PREC_PREFIX, ctx);
    if (wrapTarget) write(state, ")", CAT_CLOSE_BRACKET);
  } else {
    markMapStart(state, node.start, node.end, node);
    if (wrapTarget) write(state, "(", CAT_OTHER);
    printExpression(node.argument, state, PREC_POSTFIX, ctx);
    if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);
    if (wrapTarget) write(state, ")", CAT_CLOSE_BRACKET);
    printSpaceBeforeOperator(state, operatorCode);
    write(state, node.operator, operatorCode);
  }

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * Wraps from `PREC_PREFIX` upwards and prints its argument at `PREC_EXPONENTIATION`,
 * so a `**` operand takes parens of its own - `-a ** b` does not parse.
 *
 * A `!` written straight after a `<` records a category of its own, so that a `--`
 * printed next is spaced off it and cannot complete `<!--`.
 *
 * @param node - Unary expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printUnaryExpression(
  node: ESTree.UnaryExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_PREFIX;
  if (wrap) write(state, "(", CAT_OTHER);

  const { operator } = node;
  if (operator.length > 1) {
    // typeof, void, delete
    printSpaceBeforeIdentifier(state);
    writeWithMap(state, operator, CAT_IDENT, node.start, node.end, node);
    write(state, " ", CAT_OTHER);
  } else {
    let operatorCode = unaryOperatorCode(operator);
    printSpaceBeforeOperator(state, operatorCode);
    debugAssertLastFresh(state);
    if (operatorCode === CAT_OP_UN_NOT && state.last === CAT_LT) {
      operatorCode = CAT_OP_LT_THEN_UN_NOT;
    }
    writeWithMap(state, operator, operatorCode, node.start, node.end, node);
  }

  printValue(node.argument, COMMENTS ? node.comment : undefined, state, PREC_EXPONENTIATION, ctx);

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * Wraps from `PREC_CONDITIONAL` upwards. Both branches print at `PREC_YIELD`, which admits
 * a bare assignment or `yield` but still parenthesizes a comma sequence.
 *
 * The consequent is fenced by the `?` and `:` either side of it, so it alone never needs
 * the `in` restriction passed down.
 *
 * @param node - Conditional expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printConditionalExpression(
  node: ESTree.ConditionalExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_CONDITIONAL;

  // The parens the wrap adds are themselves enough to escape a `for` head,
  // so `in` is only forbidden further down when the expression is printed bare
  let innerCtx = 0;
  if (wrap) {
    write(state, "(", CAT_OTHER);
  } else {
    innerCtx = ctx & CTX_FORBID_IN;
  }

  // Keep an `as` or `satisfies` test grouped, by printing it at the precedence which makes it
  // parenthesize itself. Without those parentheses a regexp consequent does not survive a
  // round trip: `value as Type ? /x/ : y` re-lexes the `/` as a division.
  let testPrecedence = PREC_CONDITIONAL;
  if (TS) {
    let { test } = node;
    let testType = test.type;
    while (testType === "ParenthesizedExpression") {
      test = (test as ESTree.ParenthesizedExpression).expression;
      testType = test.type;
    }

    if (testType === "TSAsExpression" || testType === "TSSatisfiesExpression") {
      testPrecedence = PREC_COMPARE;
    }
  }

  printOperand(node.test, state, testPrecedence, innerCtx);
  if (COMMENTS && node.consequent.comment !== undefined) {
    write(state, endsWithLine(node.test.comment?.trailing) ? "?" : " ?", CAT_QUESTION);
    printExpressionComments(node.consequent, state, undefined, true);
  } else write(state, " ? ", CAT_OTHER);
  printExpression(node.consequent, state, PREC_YIELD, CTX_NONE);
  if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);
  write(
    state,
    COMMENTS
      && (endsWithLine(node.consequent.comment?.trailing) || endsWithLine(node.comment?.dangling))
      ? ": "
      : " : ",
    CAT_OTHER,
  );
  if (COMMENTS && node.alternate.comment?.trailing.length) {
    printParenthesized(node.alternate, state);
  } else {
    if (COMMENTS && node.alternate.comment !== undefined) {
      printExpressionComments(node.alternate, state);
    }
    printExpression(node.alternate, state, PREC_YIELD, innerCtx);
  }

  if (wrap) {
    if (COMMENTS && node.comment) printTrailing(node.comment.trailing, state);
    write(state, ")", CAT_CLOSE_BRACKET);
  }
}

/**
 * Wraps from `PREC_COMMA` upwards.
 * Parentheses around the sequence allow `in` even in a `for` initializer.
 * `CTX_FORBID_CALL` is cleared for the elements, since every position which sets that flag
 * also passes a precedence at or above `PREC_COMMA`, so the parens are already written by then.
 *
 * @param node - Sequence expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printSequenceExpression(
  node: ESTree.SequenceExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_COMMA;
  if (wrap) write(state, "(", CAT_OTHER);

  const innerCtx = wrap ? ctx & ~(CTX_FORBID_CALL | CTX_FORBID_IN) : ctx & ~CTX_FORBID_CALL;
  const { expressions } = node;
  const { length } = expressions;
  for (let i = 0; i < length; i++) {
    const expression = expressions[i];
    const beforeLine = COMMENTS && i + 1 < length && endsWithLine(expression.comment?.trailing);
    printExpression(expression, state, PREC_LOWEST, innerCtx, beforeLine);
    if (beforeLine) {
      write(state, ",", CAT_OTHER);
      printTrailing(expression.comment?.trailing, state);
    } else if (i + 1 < length) {
      const next = expressions[i + 1];
      if (COMMENTS && next.comment?.leading.length) {
        write(state, ",", CAT_OTHER);
        printExpressionComments(next, state, undefined, true);
      } else write(state, ", ", CAT_OTHER);
    }
  }

  if (wrap) {
    if (COMMENTS && node.comment) printTrailing(node.comment.trailing, state);
    write(state, ")", CAT_CLOSE_BRACKET);
  }
}

/**
 * Wraps from `PREC_ASSIGN` upwards, and in a `for` init (`CTX_FORBID_IN`), where JavaScriptCore
 * rejects an `in` in the params or block body (https://bugs.webkit.org/show_bug.cgi?id=313669).
 * The parens fence the body, so `CTX_FORBID_IN` is dropped on the way in.
 *
 * A concise body marks `last`, which is how an object literal body knows to parenthesize itself.
 * A TS return type has to sit between the parameters and the arrow, so those are printed separately,
 * instead of through `printParenParamsArrow`.
 *
 * @param node - Arrow function expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printArrowFunctionExpression(
  node: ESTree.ArrowFunctionExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_ASSIGN || (ctx & CTX_FORBID_IN) !== 0;
  const bodyCtx = ctx & ~CTX_FORBID_IN;

  if (wrap) write(state, "(", CAT_OTHER);

  if (node.async) {
    printSpaceBeforeIdentifier(state);
    writeWithMap(state, "async ", CAT_OTHER, node.start, node.end, node);
  }

  if (TS) printTypeParameters(node.typeParameters, state);

  const { returnType, body } = node;
  // Stripping parentheses around the body leaves its comments on the arrow.
  const comments = COMMENTS ? node.comment : null;
  const first = comments?.dangling[0];
  const bodyComments =
    first
    && body.type !== "BlockStatement"
    && (first.start >= body.end
      || (TS && returnType != null && first.start >= returnType.end)
      || /^\s*\*?\s*@type\b/u.test(first.value))
      ? comments
      : null;
  const paramComments = bodyComments ? null : comments;
  if (TS && returnType != null) {
    printParenParams(node.params, state, paramComments);
    printTypeAnnotation(returnType, state);
    write(state, " => ", CAT_OTHER);
  } else {
    printParenParamsArrow(node.params, state, paramComments);
  }

  if (body.type === "BlockStatement") {
    printFunctionBody(body, state);
  } else {
    state.last = CAT_START_OF_ARROW_EXPR;
    printValue(body, bodyComments, state, PREC_COMMA, bodyCtx);
  }

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * Only a call position binds tighter than `new`, so this wraps from `PREC_CALL` upwards.
 *
 * The callee prints at `PREC_NEW` with `CTX_FORBID_CALL`, so a call inside it parenthesizes itself,
 * rather than being taken for this `new`'s own argument list.
 *
 * @param node - New expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 */
function printNewExpression(node: ESTree.NewExpression, state: State, precedence: number): void {
  const wrap = precedence >= PREC_CALL;
  if (wrap) write(state, "(", CAT_OTHER);

  printSpaceBeforeIdentifier(state);
  if (COMMENTS && node.callee.comment?.leading.some(containsLineBreak)) {
    writeWithMap(state, "new", CAT_IDENT, node.start, node.end, node);
  } else writeWithMap(state, "new ", CAT_OTHER, node.start, node.end, node);
  printExpression(node.callee, state, PREC_NEW, CTX_FORBID_CALL);
  if (TS) printTypeArguments(node.typeArguments, state);
  printArguments(node, node.arguments, state);

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * Quasis and expressions interleave, with one more quasi than there are expressions, so the first chunk
 * is written before the loop and each iteration ends with the chunk after its substitution.
 *
 * Substitutions print from `PREC_LOWEST` with no context flags, since `${` and `}` fence them from everything around.
 *
 * @param node - Template literal
 * @param state - Printer state
 */
function printTemplateLiteral(node: ESTree.TemplateLiteral, state: State): void {
  writeWithMapNoLast(state, "`", node.start, node.end, node);

  const { quasis, expressions } = node;
  const { length } = expressions;
  const firstQuasi = quasis[0];
  writeNoLast(state, templateQuasiRaw(firstQuasi));

  for (let i = 0; i < length; i++) {
    write(state, "${", CAT_OTHER);
    if (COMMENTS && expressions[i].comment !== undefined) {
      printExpressionComments(expressions[i], state);
    }
    printExpression(expressions[i], state, PREC_LOWEST, CTX_NONE);
    writeNoLast(state, "}");

    const quasi = quasis[i + 1];
    const raw = templateQuasiRaw(quasi);
    // A TS-shaped Oxc ESTree quasi includes the substitution's closing `}` in its span.
    // The JS-shaped ESTree quasi and Oxc's Rust AST both start at the raw template text.
    if (raw.length > 0) markMapAtStartOffset(state, TS ? 1 : 0, quasi.start, quasi.end, quasi);
    writeNoLast(state, raw);
  }

  write(state, "`", CAT_OTHER);
}

/**
 * The raw text of one template chunk, ready to be written between the backticks.
 *
 * It also runs the `</script` escape, since a template can hold that sequence verbatim
 * and would otherwise close a surrounding script element.
 *
 * @param quasi - Template element
 */
function templateQuasiRaw(quasi: ESTree.TemplateElement): string {
  // Line terminators in template raws are normalized to LF at parse time.
  // TS-ESLint's `raw` keeps the source bytes, so normalize here.
  let { raw } = quasi.value;
  if (raw.includes("\r")) raw = raw.replace(/\r\n?/g, "\n");
  return escapeScriptCloseTag(raw);
}

/**
 * Wraps from `PREC_PREFIX` upwards like the other unary operators, and prints its argument
 * at `PREC_EXPONENTIATION` - `await a ** b` does not parse, so the `**` takes parens.
 *
 * @param node - Await expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printAwaitExpression(
  node: ESTree.AwaitExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_PREFIX;
  if (wrap) write(state, "(", CAT_OTHER);

  printSpaceBeforeIdentifier(state);
  writeWithMap(state, "await ", CAT_OTHER, node.start, node.end, node);
  printValue(node.argument, COMMENTS ? node.comment : undefined, state, PREC_EXPONENTIATION, ctx);

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * Wraps from `PREC_ASSIGN` upwards. The argument prints at `PREC_YIELD`, one level below assignment,
 * so a nested `yield` or an assignment stays bare while a comma sequence parenthesizes.
 *
 * @param node - Yield expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printYieldExpression(
  node: ESTree.YieldExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_ASSIGN;
  const argumentCtx = wrap ? CTX_NONE : ctx & CTX_FORBID_IN;
  if (wrap) write(state, "(", CAT_OTHER);

  printSpaceBeforeIdentifier(state);
  writeWithMap(state, "yield", CAT_IDENT, node.start, node.end, node);

  if (node.delegate) write(state, "*", CAT_OTHER);

  if (node.argument != null) {
    write(state, " ", CAT_OTHER);
    printRestrictedArgument(
      node.argument,
      state,
      PREC_YIELD,
      argumentCtx,
      COMMENTS ? node.comment?.dangling : undefined,
    );
  }

  if (wrap) {
    if (COMMENTS && node.comment) printTrailing(node.comment.trailing, state);
    write(state, ")", CAT_CLOSE_BRACKET);
  }
}

/**
 * `import(...)` takes the same wrap rule as a call, since `new import("x")` would otherwise
 * attach the argument list to the `new`.
 *
 * A `phase` prints as `import.<phase>(...)`, and import options follow the source as a second argument.
 *
 * @param node - Import expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printImportExpression(
  node: ESTree.ImportExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_NEW || (ctx & CTX_FORBID_CALL) !== 0;
  if (wrap) write(state, "(", CAT_OTHER);

  printSpaceBeforeIdentifier(state);
  writeWithMap(state, "import", CAT_IDENT, node.start, node.end, node);

  if (node.phase != null) {
    writeNoLast(state, ".");
    writeIdent(state, node.phase);
  }

  if (
    COMMENTS
    && node.comment !== undefined
    && (node.comment?.dangling.length
      || hasOuterComments(node.source)
      || (node.options && hasOuterComments(node.options)))
  ) {
    printArguments(node, node.options ? [node.source, node.options] : [node.source], state);
    if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
    return;
  }

  write(state, "(", CAT_OTHER);
  printExpression(node.source, state, PREC_COMMA, CTX_NONE);
  if (node.options != null) {
    write(state, ", ", CAT_OTHER);
    printExpression(node.options, state, PREC_COMMA, CTX_NONE);
  }
  write(state, ")", CAT_CLOSE_BRACKET);

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * A `ChainExpression` only records how far an optional chain reaches, so with nothing pressing on it
 * the node prints straight through with the outer precedence and context.
 *
 * From `PREC_POSTFIX` upwards, or under `CTX_FORBID_CALL`, the whole chain is parenthesized
 * and printed from `PREC_LOWEST` - the chain has to stop at the paren, instead of running on
 * into the enclosing member access or `new`.
 *
 * @param node - Chain expression
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printChainExpression(
  node: ESTree.ChainExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_POSTFIX || (ctx & CTX_FORBID_CALL) !== 0;
  if (wrap) {
    write(state, "(", CAT_OTHER);
    printExpression(node.expression, state, PREC_LOWEST, CTX_NONE);
    write(state, ")", CAT_CLOSE_BRACKET);
  } else {
    printExpression(node.expression, state, precedence, ctx);
  }
}

/**
 * A V8 runtime call, e.g. `%DebugPrint(x)`, which the parser only produces with its `allowV8Intrinsics` option.
 *
 * Parenthesized wherever a postfix operator follows it - a member access, a call or a tagged template -
 * and under `new`, as `oxc_codegen` does: `(%DebugPrint(x)).y`.
 *
 * @param node - V8 runtime call
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in
 * @param ctx - `CTX_*` flags describing the enclosing position
 */
function printV8IntrinsicExpression(
  node: ESTree.V8IntrinsicExpression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  const wrap = precedence >= PREC_POSTFIX || (ctx & CTX_FORBID_CALL) !== 0;
  if (wrap) write(state, "(", CAT_OTHER);

  writeWithMap(state, "%", CAT_OTHER, node.start, node.end, node);
  const { name } = node;
  writeWithMapNamed(state, name.name, name.start, name.end, name);
  printArguments(node, node.arguments, state);

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

// When the parser strips parentheses it assigns comments outside the opening
// paren to the parent, and comments inside the closing paren to the value.
export function printValue(
  value: ESTree.Expression,
  comments: ESTree.Comments | null | undefined,
  state: State,
  precedence: number,
  ctx: number,
): void {
  if (!COMMENTS || (!comments && value.comment === undefined)) {
    return printExpressionInner(value, state, precedence, ctx);
  }
  const wrap =
    !!comments?.dangling.length
    || !!value.comment?.trailing.length
    || (value.type === "ObjectExpression" && !!value.comment?.leading.length);
  if (wrap) {
    if (comments) printBefore(comments.dangling, state);
    write(state, "(", CAT_OTHER);
    printExpression(value, state, PREC_LOWEST, CTX_NONE);
    write(state, ")", CAT_CLOSE_BRACKET);
  } else if (
    value.type === "ParenthesizedExpression"
    && value.comment?.leading.length
    && withoutParens(value.expression).type === "ObjectExpression"
  ) {
    printBefore(value.comment.leading, state);
    printParenthesized(value.expression, state);
  } else printExpression(value, state, precedence, ctx);
}

export function printRestrictedArgument(
  argument: ESTree.Expression,
  state: State,
  precedence = PREC_LOWEST,
  ctx = CTX_NONE,
  dangling?: ESTree.NodeComment[],
): void {
  if (!COMMENTS) return printExpressionInner(argument, state, precedence, ctx);
  const previous = state.restrictedStart;
  state.restrictedStart = state.spilledOutputLength + state.output.length;
  if (dangling?.length) printExpressionComments(argument, state, dangling);
  else if (precedence === PREC_YIELD && argument.comment && !isNoInline(argument.comment.leading)) {
    printBefore(getComments(argument, state)!.leading, state);
  }
  const wrapped = state.restrictedStart === RESTRICTED_WRAPPED;
  printExpression(argument, state, wrapped ? PREC_LOWEST : precedence, wrapped ? CTX_NONE : ctx);
  if (state.restrictedStart === RESTRICTED_WRAPPED) write(state, ")", CAT_CLOSE_BRACKET);
  state.restrictedStart = previous;
}

function printArrayElement(
  node: ESTree.Expression | ESTree.SpreadElement,
  state: State,
  multiline: boolean,
): void {
  if (!COMMENTS || node.comment === undefined) {
    return printExpressionInner(node, state, PREC_COMMA, CTX_NONE);
  }
  if (node.type === "SequenceExpression" && node.comment?.leading.length) {
    printParenthesized(node, state);
    return;
  }
  if (multiline && node.comment) printLeading(getComments(node, state)!, state, true);
  printExpression(node, state, PREC_COMMA, CTX_NONE);
}

export function printParenthesized(node: ESTree.Expression, state: State): void {
  write(state, "(", CAT_OTHER);
  printExpression(node, state, PREC_LOWEST, CTX_NONE);
  write(state, ")", CAT_CLOSE_BRACKET);
}

function hasOperandLeading(node: ESTree.Expression, state: State): boolean {
  const group = getComments(node, state)?.leading;
  return hasPending(group, state) && (node.type === "ChainExpression" || !isNoInline(group));
}

// These parentheses belong to the caller. Printing the operand at lowest
// precedence keeps its comments inside and its end mapping before the closing paren.
function printOperand(
  node: ESTree.Expression,
  state: State,
  precedence: number,
  ctx: number,
): void {
  if (!COMMENTS || node.comment === undefined) {
    return printExpressionInner(node, state, precedence, ctx);
  }
  if (node.type === "ParenthesizedExpression") {
    const inner = node.expression;
    if (
      inner.type !== "FunctionExpression"
      && inner.type !== "ArrowFunctionExpression"
      && (hasOperandLeading(inner, state) || hasOperandLeading(node, state))
    ) {
      write(state, "(", CAT_OTHER);
      printExpressionComments(node, state);
      printExpression(inner, state, PREC_LOWEST, CTX_NONE);
      write(state, ")", CAT_CLOSE_BRACKET);
      if (node.comment) printTrailing(node.comment.trailing, state);
      return;
    }
  } else if (
    node.comment
    && (hasOperandLeading(node, state)
      || (hasPending(node.comment.trailing, state)
        && ((node.type === "SequenceExpression" && precedence >= PREC_COMMA)
          || (node.type === "ConditionalExpression" && precedence >= PREC_CONDITIONAL)
          || (node.type === "ChainExpression" && precedence >= PREC_POSTFIX))))
  ) {
    printParenthesized(node, state);
    return;
  }
  printExpression(node, state, precedence, ctx);
}
