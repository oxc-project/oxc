// Binary/logical expressions (port of `binary_expr_visitor.rs`).

import {
  getComments,
  hasPending,
  printExpressionComments,
  endsWithLine,
  printLeading,
  printTrailing,
} from "./comments.ts";
import { debugAssert, typeAssertIs } from "../asserts.ts";
import { CAT_CLOSE_BRACKET, CAT_OTHER } from "./categories.ts";
import { write } from "./write.ts";
import { printParenthesized, printExpression, printExpressionInner } from "./expression.ts";
import { BIN_PRECEDENCE, CTX_FORBID_IN, CTX_NONE, PADDED_BIN_OPERATORS } from "./operators.ts";
import {
  PREC_CALL,
  PREC_COMPARE,
  PREC_EXPONENTIATION,
  PREC_LOWEST,
  PREC_PREFIX,
} from "./precedence.ts";

import type { State } from "../state.ts";
import type { Literal, LiteralExtras } from "./types.ts";
import type {
  BinaryExpression,
  BinaryOperator,
  Expression,
  LogicalExpression,
  LogicalOperator,
  ParenthesizedExpression,
  PrivateInExpression,
} from "../../../../npm/oxc-types/types.d.ts";

/**
 * One level of the binary/logical expression chain.
 *
 * `parent` is the level above, which is waiting for this one to finish before printing
 * its own operator and right operand.
 */
interface BinaryVisitor {
  e: BinaryExpression | LogicalExpression;
  precedence: number;
  ctx: number;
  leftPrecedence: number;
  operator: BinaryOperator | LogicalOperator;
  wrap: boolean;
  wrapLeft: boolean | LeftWrapper;
  rightPrecedence: number;
  parent: BinaryVisitor | null;
}

// Only commented parens need work on the way back up the left spine.
interface LeftWrapper {
  node: ParenthesizedExpression;
  wrap: boolean;
  parent: LeftWrapper | null;
}

/**
 * Print a binary or logical expression, and its whole left-leaning chain, without recursing.
 *
 * `a + b + c + d` nests to the left as deep as it is long, so recursion would put the stack
 * at the mercy of the input. This walks down the left spine iteratively instead, and unwinds
 * through each level's `parent` to print the operators and right operands on the way back up.
 *
 * @param node - Binary or logical expression to print
 * @param state - Printer state
 * @param precedence - Precedence of the position this expression sits in, deciding parenthesisation
 * @param ctx - Context flags, carrying whether `in` is forbidden and calls are
 * @param leftType - `node.left.type`, which the caller has already read
 */
export function printBinaryish(
  node: BinaryExpression | LogicalExpression,
  state: State,
  precedence: number,
  ctx: number,
  leftType: string,
): void {
  // The pending outer levels are threaded through `parent` rather than a separate stack array
  let v: BinaryVisitor | null = {
    e: node,
    precedence,
    ctx,
    leftPrecedence: PREC_LOWEST,
    operator: node.operator,
    wrap: false,
    wrapLeft: false,
    rightPrecedence: PREC_LOWEST,
    parent: null,
  };

  // An operand can be any expression, so reading its `type` is a megamorphic load.
  // Each left operand's `type` is read once, and carried down the left spine to the next level.
  // The root's is read by the caller, for its private-in check, and passed in as `leftType`.
  let { left } = node;
  debugAssert(leftType === left.type, "`leftType` must be the `type` of `node.left`");

  // At the top of each iteration, `left` is `v.e.left`, and `leftType` is its `type`
  for (;;) {
    while (leftType === "ParenthesizedExpression") {
      left = (left as ParenthesizedExpression).expression;
      leftType = left.type;
    }

    binCheckAndPrepare(v, state, left, leftType);
    const leftComment = v.e.left.comment;
    if (leftComment !== undefined) state.hasComments = true;
    if (
      leftComment
      && v.e.left === left
      && hasPending(getComments(v.e.left, state)?.leading, state)
    ) {
      write(state, "(", CAT_OTHER);
      v.wrapLeft = true;
      v.leftPrecedence = PREC_LOWEST;
    }

    let nextLeft;
    if (leftType === "BinaryExpression") {
      nextLeft = (left as BinaryExpression | PrivateInExpression).left;
      leftType = nextLeft.type;

      if (leftType === "PrivateIdentifier") {
        // Private-in expression as the left operand
        printExpression(v.e.left, state, v.leftPrecedence, v.ctx);
        binVisitRightAndFinish(v, state);
        break;
      }

      typeAssertIs<BinaryExpression>(left);
      typeAssertIs<Expression>(nextLeft);
    } else if (leftType === "LogicalExpression") {
      typeAssertIs<LogicalExpression>(left);
      nextLeft = left.left;
      leftType = nextLeft.type;
    } else {
      // `v.e.left` prints, not the unwrapped `left` - a `ParenthesizedExpression` around a function
      // expression is how Oxc's `pife` flag reaches this printer, and the arm for it in `printExpression`
      // writes those parens back. Around anything else the wrapper is transparent, forwarding
      // this precedence and `ctx` unchanged.
      if (leftComment) printExpression(v.e.left, state, v.leftPrecedence, v.ctx);
      else printExpressionInner(v.e.left, state, v.leftPrecedence, v.ctx);
      binVisitRightAndFinish(v, state);
      break;
    }

    const leftCtx: number = v.e.left === left ? v.ctx : openLeftWrappers(v, state);
    if (left.comment) {
      state.hasComments = true;
      printLeading(left.comment, state);
    }
    v = {
      e: left,
      precedence: v.leftPrecedence,
      ctx: leftCtx,
      leftPrecedence: PREC_LOWEST,
      operator: v.operator,
      wrap: false,
      wrapLeft: false,
      rightPrecedence: PREC_LOWEST,
      parent: v,
    };

    left = nextLeft;
  }

  while ((v = v.parent) !== null) {
    binVisitRightAndFinish(v, state);
  }
}

// Match printExpression's parentheses without recursing back into printBinaryish.
function openLeftWrappers(v: BinaryVisitor, state: State): number {
  let node = v.e.left;
  let { ctx } = v;
  let wrappers: LeftWrapper | null = null;
  while (node.type === "ParenthesizedExpression") {
    if (node.comment) printLeading(node.comment, state);
    const child = node.expression.comment;
    const wrap = !!child && (hasPending(child.leading, state) || hasPending(child.trailing, state));
    if (wrap) {
      write(state, "(", CAT_OTHER);
      v.leftPrecedence = PREC_LOWEST;
      ctx = CTX_NONE;
    }
    if (wrap || node.comment?.trailing.length) wrappers = { node, wrap, parent: wrappers };
    node = node.expression;
  }
  if (wrappers) v.wrapLeft = wrappers;
  return ctx;
}

/**
 * Work out whether one level of the chain needs parentheses, write the opening one if so,
 * and settle the precedences its two operands are printed at.
 *
 * `**` is right associative, so its left operand binds tighter, and the rest are the other way round.
 * `??` may not sit unparenthesized beside `&&` or `||`, which is why either operand can be forced up to `PREC_PREFIX`.
 *
 * @param v - The level being prepared. Its `operator` holds the parent level's operator on entry,
 *   and is replaced with this level's own.
 * @param state - Printer state
 * @param left - `v.e.left`, with any parens unwrapped
 * @param leftType - `left.type`
 */
function binCheckAndPrepare(
  v: BinaryVisitor,
  state: State,
  left: Expression,
  leftType: string,
): void {
  const { e } = v;
  const eOperator = e.operator;
  const ePrecedence = BIN_PRECEDENCE[eOperator];

  // No parens if both sides use the same logical operator
  const precedenceCheck =
    v.precedence >= ePrecedence
    && (!isLogicalOperator(v.operator) || v.precedence !== BIN_PRECEDENCE[v.operator]);
  v.operator = eOperator;
  v.wrap = precedenceCheck || (eOperator === "in" && (v.ctx & CTX_FORBID_IN) !== 0);

  if (v.wrap) {
    write(state, "(", CAT_OTHER);
    v.ctx &= ~CTX_FORBID_IN;
  }
  // One level below the operator's own precedence. The precedence scale has no gaps, so this is
  // subtraction rather than a second table - `BinaryOperator::lower_precedence` in `oxc_syntax`
  // names the adjacent variant for each operator, which comes to the same thing.
  const lower = ePrecedence - 1;
  v.leftPrecedence = lower;
  v.rightPrecedence = lower;

  if (ePrecedence === PREC_EXPONENTIATION) {
    // Right-associative
    v.leftPrecedence = ePrecedence;
  } else {
    // All other binary/logical operators are left-associative
    v.rightPrecedence = ePrecedence;
  }

  // The operands can be any expression, so reading their `type` is a megamorphic load.
  // The left operand arrives from `printBinaryish` already unwrapped, with its `type` already read.
  // The right operand's `type` is read only once, while unwrapping parens.
  if (eOperator === "??") {
    // Nullish coalescing cannot mix with && / || unparenthesized
    if (leftType === "LogicalExpression" && (left as LogicalExpression).operator !== "??") {
      v.leftPrecedence = PREC_PREFIX;
    }

    let { right } = e;
    let rightType = right.type;
    while (rightType === "ParenthesizedExpression") {
      right = (right as ParenthesizedExpression).expression;
      rightType = right.type;
    }
    if (rightType === "LogicalExpression" && (right as LogicalExpression).operator !== "??") {
      v.rightPrecedence = PREC_PREFIX;
    }
  } else if (eOperator === "**") {
    // The base of `**` must be an `UpdateExpression`.
    // Unary/await bases and negative-printing literals must be parenthesized.
    if (
      leftType === "UnaryExpression"
      || leftType === "AwaitExpression"
      || (TS && leftType === "TSTypeAssertion")
      || (leftType === "Literal"
        && (typeof (left as Literal).value === "number" || (left as LiteralExtras).bigint != null))
    ) {
      v.leftPrecedence = PREC_CALL;
    }
  } else if (
    TS
    && (eOperator === "|" || eOperator === "&")
    && (leftType === "TSAsExpression" || leftType === "TSSatisfiesExpression")
  ) {
    v.leftPrecedence = PREC_COMPARE;
  }
}

/**
 * Whether an operator is one of the three which `??` may not mix with unparenthesized.
 *
 * @param operator - Operator
 */
function isLogicalOperator(operator: string): boolean {
  return operator === "&&" || operator === "||" || operator === "??";
}

/**
 * Finish one level of the chain - its operator, its right operand, and its closing parenthesis.
 *
 * @param v - Level of the chain to finish
 * @param state - Printer state
 */
function binVisitRightAndFinish(v: BinaryVisitor, state: State): void {
  if (v.wrapLeft === true) write(state, ")", CAT_CLOSE_BRACKET);
  else if (v.wrapLeft) {
    for (let wrapper: LeftWrapper | null = v.wrapLeft; wrapper; wrapper = wrapper.parent) {
      if (wrapper.wrap) write(state, ")", CAT_CLOSE_BRACKET);
      if (wrapper.node.comment) printTrailing(wrapper.node.comment.trailing, state);
    }
  }
  const operator = PADDED_BIN_OPERATORS[v.operator];
  // A transformed tree can introduce its first commented node on the right.
  if (!state.hasComments && !v.wrapLeft && v.e.right.comment === undefined) {
    write(state, operator, CAT_OTHER);
    printExpressionInner(v.e.right, state, v.rightPrecedence, v.ctx);
    if (v.wrap) write(state, ")", CAT_CLOSE_BRACKET);
    return;
  }
  write(
    state,
    state.last !== CAT_CLOSE_BRACKET && endsWithLine(v.e.left.comment?.trailing)
      ? operator.trimStart()
      : operator,
    CAT_OTHER,
  );
  const { right } = v.e;
  if (v.e.comment !== undefined) printExpressionComments(right, state, v.e.comment?.dangling);
  if (right.comment?.trailing.length) printParenthesized(right, state);
  else printExpression(right, state, v.rightPrecedence, v.ctx);
  if (v.wrap) {
    if (v.e.comment) printTrailing(v.e.comment.trailing, state);
    write(state, ")", CAT_CLOSE_BRACKET);
  }
  if (v.parent && v.e.comment) printTrailing(v.e.comment.trailing, state);
}
