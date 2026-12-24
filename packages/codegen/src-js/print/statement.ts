// Statements.

import { printIdentifier } from "./identifier.ts";
import {
  getComments,
  hasOuterComments,
  printBefore,
  printBeforeToken,
  endsWithLine,
  printProgramComments,
  printStandalone,
  printStatementLeading,
  printLeading,
  printTrailing,
  printDangling,
} from "./comments.ts";
import { debugAssert, typeAssertIs } from "../asserts.ts";
import { printAssignmentTarget } from "./assignment_target.ts";
import { printBindingPattern } from "./binding_pattern.ts";
import {
  CAT_CLOSE_BRACKET,
  CAT_IDENT,
  CAT_OP_UN_NOT,
  CAT_OTHER,
  CAT_START_OF_STMT,
} from "./categories.ts";
import {
  markMapStart,
  write,
  writeIdent,
  writeNoLast,
  writeWithMap,
  writeWithMapEnd,
  writeWithMapNoLast,
} from "./write.ts";
import { printClass } from "./class.ts";
import {
  printExpression,
  printParenthesized,
  printRestrictedArgument,
  printValue,
} from "./expression.ts";
import { printFunction } from "./function.ts";
import { printSpaceBeforeIdentifier } from "./space.ts";
import { printIndent } from "./indent.ts";
import {
  printExportAllDeclaration,
  printExportDefaultDeclaration,
  printExportNamedDeclaration,
  printImportDeclaration,
} from "./module.ts";
import { CTX_FORBID_IN, CTX_NONE } from "./operators.ts";
import { isLetIdentifier } from "./parens.ts";
import { PREC_COMMA, PREC_LOWEST } from "./precedence.ts";
import {
  printTSEnumDeclaration,
  printTSImportEqualsDeclaration,
  printTSInterfaceDeclaration,
  printTSModuleDeclaration,
  printTSTypeAliasDeclaration,
  printTypeAnnotation,
} from "./typescript.ts";
import { throwUnknownNode } from "./types.ts";

import type { State } from "../state.ts";
import type { Literal, UnhandledNodes } from "./types.ts";
import type * as ESTree from "../../../../npm/oxc-types/types.d.ts";

/**
 * Entry point for a whole file.
 * A hashbang is written ahead of everything else, since it is only legal on the first line.
 *
 * @param node - Program
 * @param state - Printer state
 */
export function printProgram(node: ESTree.Program, state: State): void {
  if (node.hashbang != null) {
    writeNoLast(state, "#!");
    writeNoLast(state, node.hashbang.value);
    write(state, "\n", CAT_OTHER);
    if (COMMENTS && node.hashbang.comment) printStandalone(node.hashbang.comment.trailing, state);
  }

  if (COMMENTS && node.comment) printProgramComments(node.comment, state);
  printDirectivesAndStatements(node.body, state);
  if (COMMENTS && node.comment) printStandalone(node.comment.trailing, state);
}

/**
 * A directive prologue followed by ordinary statements. Directives are taken from the front for as long
 * as they keep coming, and everything from the first non-directive onwards prints normally.
 *
 * The handover is the delicate part - a string literal statement arriving right after the prologue
 * has to be kept from being read back as one more directive.
 *
 * @param body - Directives and statements
 * @param state - Printer state
 */
export function printDirectivesAndStatements(
  body: Array<ESTree.Directive | ESTree.Statement>,
  state: State,
): void {
  const { length } = body;
  if (length === 0) return;

  let i = 0;
  let stmt = body[0];
  while (stmt.type === "ExpressionStatement") {
    if (stmt.directive != null) {
      typeAssertIs<ESTree.Directive>(stmt);
      if (COMMENTS && stmt.comment) printStatementLeading(stmt.comment, state);
      printDirective(stmt, state);
      if (COMMENTS && stmt.comment) printStandalone(stmt.comment.trailing, state);
      if (++i >= length) return;
      stmt = body[i];
    } else {
      // Ensure a string literal (only possible via parentheses, since a bare one would be a directive)
      // as 1st statement or after other real directives, is not re-parsed as a directive.
      // The expression can be anything, so its `type` is a megamorphic load - read it once while unwrapping parens.
      let inner = stmt.expression,
        innerType = inner.type;
      while (innerType === "ParenthesizedExpression") {
        inner = (inner as ESTree.ParenthesizedExpression).expression;
        innerType = inner.type;
      }

      if (innerType === "Literal") {
        typeAssertIs<Literal>(inner);
        const innerValue = inner.value;
        if (typeof innerValue === "string") {
          if (COMMENTS && stmt.comment) printStatementLeading(stmt.comment, state);
          const mapsIndent = state.indentLevel > 0 || state.pendingIndentAsSpace;
          printIndent(state);
          if (mapsIndent) markMapStart(state, stmt.start, stmt.end, stmt);
          const wrapped =
            COMMENTS
            && stmt.expression.type === "ParenthesizedExpression"
            && hasOuterComments(stmt.expression.expression);
          if (!wrapped) writeNoLast(state, "(");
          printExpression(stmt.expression, state, PREC_LOWEST, CTX_NONE);
          if (!wrapped) write(state, ")", CAT_CLOSE_BRACKET);
          if (COMMENTS && stmt.comment) printTrailing(stmt.comment.dangling, state);
          write(state, ";\n", CAT_OTHER);
          if (COMMENTS && stmt.comment) printStandalone(stmt.comment.trailing, state);
          i++;
        }
      }

      break;
    }
  }

  for (; i < length; i++) {
    printStatement(body[i], state);
  }
}

/**
 * Directives print from their raw source text, so the quote has to be chosen to suit the text
 * rather than the other way round - the scan takes the first unescaped `"` or `'` and quotes with
 * the other one.
 *
 * @param stmt - Directive
 * @param state - Printer state
 */
function printDirective(stmt: ESTree.Directive, state: State): void {
  printIndent(state);

  const { directive } = stmt;

  // A directive may not contain an escape sequence or line continuation,
  // so print the raw `directive` value with a quote character it doesn't contain.
  let quote = '"';
  const { length } = directive;
  for (let i = 0; i < length; i++) {
    const char = directive[i];
    if (char === '"') {
      quote = "'";
      break;
    } else if (char === "'") {
      break;
    } else if (char === "\\") {
      i++;
    }
  }

  writeWithMapNoLast(state, quote, stmt.start, stmt.end, stmt);
  writeNoLast(state, directive);
  writeNoLast(state, quote);
  if (COMMENTS && stmt.expression.comment) printTrailing(stmt.expression.comment.trailing, state);
  write(state, ";\n", CAT_OTHER);
}

/**
 * Dispatch point for statements, and the counterpart to `printExpression`. Unknown types throw.
 *
 * Each case owns its own leading indent and its trailing newline, so a statement always leaves
 * the output at the start of a fresh line for the next one.
 *
 * @param node - Statement
 * @param state - Printer state
 */
export function printStatement(node: ESTree.Statement, state: State): void {
  const comment = COMMENTS ? node.comment : undefined;
  if (comment) printStatementComments(node, comment, state);
  // Arms are ordered roughly in order of most common nodes.
  // V8 turns this into (essentially) as chain of `if ... else if ... else if...`,
  // so making common nodes short-circuit early is a large perf boost.
  switch (node.type) {
    case "ExpressionStatement":
      printExpressionStatement(node, state);
      break;
    case "VariableDeclaration":
      printIndent(state);
      printVariableDeclaration(node, state, CTX_NONE);
      write(state, ";\n", CAT_OTHER);
      break;
    case "BlockStatement":
      printIndent(state);
      printBlockStatement(node, state);
      write(state, "\n", CAT_OTHER);
      break;
    case "IfStatement":
      printIndent(state);
      printIf(node, state);
      break;
    case "ReturnStatement":
      printReturnStatement(node, state);
      break;
    case "FunctionDeclaration":
      printIndent(state);
      printFunction(node, state);
      write(state, "\n", CAT_OTHER);
      break;
    case "ForStatement":
      printForStatement(node, state);
      break;
    case "WhileStatement":
      printWhileStatement(node, state);
      break;
    case "DoWhileStatement":
      printDoWhileStatement(node, state);
      break;
    case "SwitchStatement":
      printSwitchStatement(node, state);
      break;
    case "BreakStatement":
    case "ContinueStatement": {
      printIndent(state);
      printSpaceBeforeIdentifier(state);
      const keyword = node.type === "BreakStatement" ? "break" : "continue";
      writeWithMap(state, keyword, CAT_IDENT, node.start, node.end, node);
      if (node.label != null) {
        write(state, " ", CAT_OTHER);
        if (COMMENTS && node.label.comment) printBeforeToken(node.label.comment.leading, state);
        printIdentifier(node.label, state);
      }
      write(state, ";\n", CAT_OTHER);
      break;
    }
    case "TryStatement":
      printTryStatement(node, state);
      break;
    case "ThrowStatement":
      printIndent(state);
      printSpaceBeforeIdentifier(state);
      writeWithMap(state, "throw ", CAT_OTHER, node.start, node.end, node);
      printRestrictedArgument(node.argument, state);
      if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);
      write(state, ";\n", CAT_OTHER);
      break;
    case "ForInStatement":
      printForInStatement(node, state);
      break;
    case "ForOfStatement":
      printForOfStatement(node, state);
      break;
    case "ClassDeclaration":
      printIndent(state);
      printClass(node, state);
      write(state, "\n", CAT_OTHER);
      break;
    case "LabeledStatement":
      printIndent(state);
      printSpaceBeforeIdentifier(state);
      markMapStart(state, node.start, node.end, node);
      printIdentifier(node.label, state);
      write(state, ":", CAT_OTHER);
      printBody(node.body, state);
      break;
    case "EmptyStatement":
      printIndent(state);
      writeWithMap(state, ";\n", CAT_OTHER, node.start, node.end, node);
      break;
    case "ImportDeclaration":
      printImportDeclaration(node, state);
      break;
    case "ExportNamedDeclaration":
      printExportNamedDeclaration(node, state);
      break;
    case "ExportDefaultDeclaration":
      printExportDefaultDeclaration(node, state);
      break;
    case "ExportAllDeclaration":
      printExportAllDeclaration(node, state);
      break;
    case "WithStatement":
      printIndent(state);
      printSpaceBeforeIdentifier(state);
      writeWithMap(state, "with(", CAT_OTHER, node.start, node.end, node);
      printExpression(node.object, state, PREC_LOWEST, CTX_NONE);
      write(state, ")", CAT_CLOSE_BRACKET);
      printBody(node.body, state);
      break;
    case "DebuggerStatement":
      printIndent(state);
      printSpaceBeforeIdentifier(state);
      writeWithMap(state, "debugger;\n", CAT_OTHER, node.start, node.end, node);
      break;
    /* IF TS */
    case "TSModuleDeclaration":
      printIndent(state);
      printTSModuleDeclaration(node, state);
      write(state, "\n", CAT_OTHER);
      break;
    case "TSInterfaceDeclaration":
      printIndent(state);
      printTSInterfaceDeclaration(node, state);
      write(state, "\n", CAT_OTHER);
      break;
    case "TSTypeAliasDeclaration":
      printIndent(state);
      printTSTypeAliasDeclaration(node, state);
      write(state, ";\n", CAT_OTHER);
      break;
    case "TSEnumDeclaration":
      printIndent(state);
      printTSEnumDeclaration(node, state);
      write(state, "\n", CAT_OTHER);
      break;
    case "TSImportEqualsDeclaration":
      printIndent(state);
      printTSImportEqualsDeclaration(node, state);
      write(state, ";\n", CAT_OTHER);
      break;
    case "TSDeclareFunction":
      printIndent(state);
      printFunction(node, state);
      write(state, "\n", CAT_OTHER);
      break;
    case "TSExportAssignment":
      printIndent(state);
      write(state, "export = ", CAT_OTHER);
      printExpression(node.expression, state, PREC_COMMA, CTX_NONE);
      write(state, ";\n", CAT_OTHER);
      break;
    case "TSNamespaceExportDeclaration":
      printIndent(state);
      write(state, "export as namespace ", CAT_OTHER);
      printIdentifier(node.id, state);
      write(state, ";\n", CAT_OTHER);
      break;
    /* END_IF */
    default:
      throwUnknownNode(
        node as Exclude<
          UnhandledNodes<typeof node, typeof node.type>,
          // Expressions, which are never statements - in statement position they're wrapped in an `ExpressionStatement`
          | (ESTree.Function & { type: "FunctionExpression" })
          | (ESTree.Class & { type: "ClassExpression" })
          // Only ever the `value` of a method with no body, never a statement
          | (ESTree.Function & { type: "TSEmptyBodyFunctionExpression" })
        >,
        "statement",
      );
  }
  if (comment) printStandalone(comment.trailing, state);
}

function printStatementComments(
  node: ESTree.Statement,
  comment: ESTree.Comments,
  state: State,
): void {
  const inline =
    node.type === "BlockStatement"
    || (node.type === "ExpressionStatement" && comment.dangling[0]?.start >= node.expression.end)
    || node.type === "ReturnStatement"
    || node.type === "ThrowStatement"
    || (node.type === "SwitchStatement" && node.cases.length === 0)
    || (node.type === "FunctionDeclaration"
      && (node.id == null || !comment.dangling.length || comment.dangling[0].start >= node.id.end))
    || node.type === "ExportNamedDeclaration"
    || node.type === "ExportAllDeclaration"
    || (TS
      && node.type === "TSModuleDeclaration"
      && node.kind === "module"
      && node.attributes != null)
    || (node.type === "ImportDeclaration" && !!node.attributes?.length);
  printStatementLeading(getComments(node, state)!, state, !inline);
}

/**
 * Marks `last` as the start of a statement, which is how an object literal or an object destructuring assignment
 * printed there knows to parenthesize itself.
 *
 * The indent is written first, so the mark is the last thing to touch `last` before the expression.
 *
 * @param node - Expression statement
 * @param state - Printer state
 */
function printExpressionStatement(node: ESTree.ExpressionStatement, state: State): void {
  const mapsIndent = state.indentLevel > 0 || state.pendingIndentAsSpace;
  printIndent(state);
  if (mapsIndent) markMapStart(state, node.start, node.end, node);
  state.last = CAT_START_OF_STMT;
  const { expression } = node;
  if (
    COMMENTS
    && expression.type === "AssignmentExpression"
    && expression.left.type === "ObjectPattern"
    && expression.comment?.leading.length
  ) {
    printParenthesized(expression, state);
  } else printExpression(expression, state, PREC_LOWEST, CTX_NONE);
  if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);
  write(state, ";\n", CAT_OTHER);
}

/**
 * Shared by the standalone declaration and the `for` and `for-in` heads, which is why it writes no
 * indent and no terminator - the caller supplies both.
 *
 * @param node - Variable declaration
 * @param state - Printer state
 * @param ctx - Passed to every initializer, so a `for` head can hand down `CTX_FORBID_IN` and stop an
 *   `in` operator there being read as the head's own.
 */
export function printVariableDeclaration(
  node: ESTree.VariableDeclaration,
  state: State,
  ctx: number,
): void {
  if (COMMENTS && node.comment) printLeading(node.comment, state);
  printSpaceBeforeIdentifier(state);

  // The node's mapping goes on whichever of these is written first
  const declare = TS && node.declare;
  if (declare) {
    writeWithMap(state, "declare ", CAT_OTHER, node.start, node.end, node);
    writeIdent(state, node.kind);
  } else {
    writeWithMap(state, node.kind, CAT_IDENT, node.start, node.end, node);
  }

  const { declarations } = node;
  const { length } = declarations;
  if (length > 0) write(state, " ", CAT_OTHER);
  if (COMMENTS && node.comment) printBefore(node.comment.dangling, state);

  for (let i = 0; i < length; i++) {
    if (i > 0) write(state, ", ", CAT_OTHER);

    const declarator = declarations[i];
    if (COMMENTS && declarator.comment) printLeading(declarator.comment, state);
    const { id } = declarator;
    if (TS && declarator.definite) {
      // `let x!: T` - the `!` sits between the name and its annotation
      typeAssertIs<ESTree.BindingIdentifier>(id);
      printSpaceBeforeIdentifier(state);
      printIdentifier(id, state);
      write(state, "!", CAT_OP_UN_NOT);
      if (id.typeAnnotation != null) {
        printTypeAnnotation(id.typeAnnotation, state);
      }
    } else {
      printBindingPattern(id, state);
    }

    if (declarator.init != null) {
      write(state, " = ", CAT_OTHER);
      printValue(
        declarator.init,
        COMMENTS ? declarator.comment : undefined,
        state,
        PREC_COMMA,
        ctx,
      );
    }
    if (COMMENTS && declarator.comment) printTrailing(declarator.comment.trailing, state);
  }
}

/**
 * An empty block prints as `{}` with no line break inside. Otherwise the body prints one statement
 * per line, a level deeper, with the closing brace back at the caller's level.
 *
 * Nothing is written before the opening brace or after the closing one, so callers can attach
 * ` else`, ` catch` or a newline themselves.
 *
 * @param block - Block statement
 * @param state - Printer state
 */
function printBlockStatement(block: ESTree.BlockStatement, state: State): void {
  if (COMMENTS && block.comment) printLeading(block.comment, state);
  const { body } = block;
  const { length } = body;
  if (length === 0 && (!COMMENTS || !block.comment?.dangling.length)) {
    writeWithMapNoLast(state, "{", block.start, block.end, block);
    writeWithMapEnd(state, "}", CAT_OTHER, block.start, block.end, block);
    return;
  }

  writeWithMap(state, "{\n", CAT_OTHER, block.start, block.end, block);
  state.indentLevel++;

  for (let i = 0; i < length; i++) {
    printStatement(body[i], state);
  }
  if (COMMENTS && block.comment) printStandalone(block.comment.dangling, state);

  state.indentLevel--;
  printIndent(state);
  writeWithMapEnd(state, "}", CAT_OTHER, block.start, block.end, block);
}

/**
 * An `else if` chain prints flat, by recursing on an `IfStatement` alternate rather than treating
 * it as a nested body.
 *
 * A non-block consequent which trails off into a dangling `if` is given braces, so a following
 * `else` cannot attach to the wrong one - see `wrapToAvoidAmbiguousElse`.
 *
 * @param node - If statement
 * @param state - Printer state
 */
function printIf(node: ESTree.IfStatement, state: State): void {
  printSpaceBeforeIdentifier(state);

  writeWithMap(state, "if (", CAT_OTHER, node.start, node.end, node);

  printExpression(node.test, state, PREC_LOWEST, CTX_NONE);

  const { consequent, alternate } = node;
  if (consequent.type === "BlockStatement") {
    write(state, ") ", CAT_OTHER);
    printBlockStatement(consequent, state);
    if (COMMENTS && consequent.comment) printTrailing(consequent.comment.trailing, state);
    if (!COMMENTS || !endsWithLine(consequent.comment?.trailing)) {
      write(state, alternate != null ? " " : "\n", CAT_OTHER);
    }
  } else if (wrapToAvoidAmbiguousElse(consequent)) {
    writeNoLast(state, ") ");
    writeWithMap(state, "{\n", CAT_OTHER, consequent.start, consequent.end, consequent);
    state.indentLevel++;
    printStatement(consequent, state);
    state.indentLevel--;
    printIndent(state);
    writeWithMapEnd(state, "}", CAT_OTHER, consequent.start, consequent.end, consequent);
    write(state, alternate != null ? " " : "\n", CAT_OTHER);
  } else {
    write(state, ")", CAT_CLOSE_BRACKET);
    printBody(consequent, state);
    if (alternate != null) printIndent(state);
  }

  if (alternate != null) {
    printSpaceBeforeIdentifier(state);

    writeIdent(state, "else");

    const alternateType = alternate.type;
    if (alternateType === "BlockStatement") {
      write(state, " ", CAT_OTHER);
      printBlockStatement(alternate, state);
      write(state, "\n", CAT_OTHER);
    } else if (alternateType === "IfStatement") {
      if (
        !COMMENTS
        || (!alternate.comment?.leading.some((c) => c.type === "Line")
          && !alternate.comment?.dangling.some((c) => c.type === "Line"))
      ) {
        write(state, " ", CAT_OTHER);
      }
      if (COMMENTS && alternate.comment) {
        printLeading(alternate.comment, state);
        printBefore(alternate.comment.dangling, state);
      }
      printIf(alternate, state);
    } else {
      printBody(alternate, state);
    }
  }
}

/**
 * Whether a statement trails off into an `if` with no `else`, which would swallow an `else` written after it.
 *
 * Only the trailing position is followed - a loop, `with` or label body, and an `if` alternate -
 * since that is where a following `else` would land.
 *
 * @param stmt - Statement
 */
function wrapToAvoidAmbiguousElse(stmt: ESTree.Statement): boolean {
  for (;;) {
    switch (stmt.type) {
      case "IfStatement":
        if (stmt.alternate == null) return true;
        stmt = stmt.alternate;
        break;
      case "ForStatement":
      case "ForOfStatement":
      case "ForInStatement":
      case "WhileStatement":
      case "WithStatement":
      case "LabeledStatement":
        stmt = stmt.body;
        break;
      default:
        return false;
    }
  }
}

/**
 * With an argument the space after `return` is part of the same write.
 * With none, the keyword is recorded as an identifier, so anything printed after it keeps a separating space.
 *
 * @param node - Return statement
 * @param state - Printer state
 */
function printReturnStatement(node: ESTree.ReturnStatement, state: State): void {
  printIndent(state);
  printSpaceBeforeIdentifier(state);

  const { argument } = node;
  if (argument != null) {
    writeWithMap(state, "return ", CAT_OTHER, node.start, node.end, node);
    printRestrictedArgument(argument, state);
  } else {
    writeWithMap(state, "return", CAT_IDENT, node.start, node.end, node);
  }
  if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);
  write(state, ";\n", CAT_OTHER);
}

/**
 * The catch binding is optional, so an absent `param` prints a bare `catch` block rather than an empty pair of parens.
 * The handler and the finalizer are each written only if present.
 *
 * @param node - Try statement
 * @param state - Printer state
 */
function printTryStatement(node: ESTree.TryStatement, state: State): void {
  printIndent(state);
  printSpaceBeforeIdentifier(state);

  writeWithMap(state, "try ", CAT_OTHER, node.start, node.end, node);

  printBlockStatement(node.block, state);

  const { handler } = node;
  if (handler != null) {
    if (COMMENTS && node.block.comment) printTrailing(node.block.comment.trailing, state);
    if (!COMMENTS || !endsWithLine(node.block.comment?.trailing)) write(state, " ", CAT_OTHER);
    if (COMMENTS && handler.comment) printLeading(handler.comment, state);
    writeIdent(state, "catch");
    if (COMMENTS && handler.comment) printTrailing(handler.comment.dangling, state);

    if (handler.param != null) {
      write(state, " (", CAT_OTHER);
      printBindingPattern(handler.param, state);
      write(state, ")", CAT_CLOSE_BRACKET);
    }

    write(state, " ", CAT_OTHER);
    printBlockStatement(handler.body, state);
  }

  if (node.finalizer != null) {
    const preceding = handler ?? node.block;
    if (COMMENTS && preceding.comment) printTrailing(preceding.comment.trailing, state);
    write(
      state,
      COMMENTS && endsWithLine(preceding.comment?.trailing) ? "finally " : " finally ",
      CAT_OTHER,
    );
    printBlockStatement(node.finalizer, state);
  }

  write(state, "\n", CAT_OTHER);
}

/**
 * A switch with no cases prints as `{}` on the same line. Otherwise the cases sit one level in,
 * and each indents its own statements again - see `printSwitchCase`.
 *
 * @param node - Switch statement
 * @param state - Printer state
 */
function printSwitchStatement(node: ESTree.SwitchStatement, state: State): void {
  printIndent(state);
  printSpaceBeforeIdentifier(state);

  writeWithMap(state, "switch (", CAT_OTHER, node.start, node.end, node);
  printExpression(node.discriminant, state, PREC_LOWEST, CTX_NONE);
  write(state, ") ", CAT_OTHER);

  const { cases } = node;
  const { length } = cases;
  if (length === 0) {
    writeWithMapNoLast(state, "{", node.start, node.end, node);
    if (COMMENTS && node.comment) printDangling(node.comment.dangling, state, true);
    writeWithMapEnd(state, "}\n", CAT_OTHER, node.start, node.end, node);
    return;
  }

  writeWithMap(state, "{\n", CAT_OTHER, node.start, node.end, node);
  state.indentLevel++;

  for (let i = 0; i < length; i++) {
    const clause = cases[i];
    if (COMMENTS && clause.comment) printStatementLeading(clause.comment, state);
    printSwitchCase(clause, state);
    if (COMMENTS && clause.comment) printStandalone(clause.comment.trailing, state);
  }

  state.indentLevel--;
  printIndent(state);
  writeWithMapEnd(state, "}\n", CAT_OTHER, node.start, node.end, node);
}

/**
 * A case with exactly one statement hands it to `printBody`, which keeps it on the line of the `case`.
 * Any other count goes onto separate lines a level deeper, so an empty case prints as just its label.
 *
 * @param node - Switch case
 * @param state - Printer state
 */
function printSwitchCase(node: ESTree.SwitchCase, state: State): void {
  printIndent(state);

  if (node.test != null) {
    writeWithMap(state, "case ", CAT_OTHER, node.start, node.end, node);
    printExpression(node.test, state, PREC_LOWEST, CTX_NONE);
  } else {
    writeWithMap(state, "default", CAT_IDENT, node.start, node.end, node);
  }

  if (COMMENTS && node.comment) printTrailing(node.comment.dangling, state);
  write(state, ":", CAT_OTHER);

  const { consequent } = node;
  const { length } = consequent;
  if (length === 1) {
    printBody(consequent[0], state);
    return;
  }

  write(state, "\n", CAT_OTHER);
  state.indentLevel++;

  for (let i = 0; i < length; i++) {
    printStatement(consequent[i], state);
  }

  state.indentLevel--;
}

/**
 * The test is fenced by its own parens, so it prints from `PREC_LOWEST` with no context flags,
 * and the body goes through `printBody` like every other loop here.
 *
 * @param node - While statement
 * @param state - Printer state
 */
function printWhileStatement(node: ESTree.WhileStatement, state: State): void {
  printIndent(state);
  printSpaceBeforeIdentifier(state);

  writeWithMap(state, "while (", CAT_OTHER, node.start, node.end, node);
  printExpression(node.test, state, PREC_LOWEST, CTX_NONE);
  write(state, ")", CAT_CLOSE_BRACKET);

  printBody(node.body, state);
}

/**
 * Three body shapes with their own spacing - a block sits inline between `do` and `while`,
 * an empty body prints as a bare `;`, and anything else takes its own indented line
 * with the `while` returned to the outer level.
 *
 * The closing `);` is always written out rather than left to ASI.
 *
 * @param node - Do-while statement
 * @param state - Printer state
 */
function printDoWhileStatement(node: ESTree.DoWhileStatement, state: State): void {
  printIndent(state);
  printSpaceBeforeIdentifier(state);

  writeWithMap(state, "do", CAT_IDENT, node.start, node.end, node);

  const { body } = node;
  const bodyType = body.type;
  if (bodyType === "BlockStatement") {
    write(state, " ", CAT_OTHER);
    printBlockStatement(body, state);
    if (COMMENTS && body.comment) printTrailing(body.comment.trailing, state);
    if (!COMMENTS || !endsWithLine(body.comment?.trailing)) write(state, " ", CAT_OTHER);
  } else if (COMMENTS && bodyType === "EmptyStatement" && body.comment) {
    state.pendingIndentAsSpace = true;
    printStatement(body, state);
    printIndent(state);
  } else if (bodyType === "EmptyStatement") {
    writeWithMap(state, ";\n", CAT_OTHER, body.start, body.end, body);
    printIndent(state);
  } else {
    write(state, "\n", CAT_OTHER);
    state.indentLevel++;
    printStatement(body, state);
    state.indentLevel--;
    printIndent(state);
  }

  write(state, "while (", CAT_OTHER);
  printExpression(node.test, state, PREC_LOWEST, CTX_NONE);
  write(state, ");\n", CAT_OTHER);
}

/**
 * The init prints with `CTX_FORBID_IN`, so an `in` operator there parenthesizes itself instead of
 * turning the head into a `for-in`.
 *
 * An absent test or update still writes its `;`, which is why those cases fold the separator,
 * and for the update the closing paren too, into a single write.
 *
 * @param node - For statement
 * @param state - Printer state
 */
function printForStatement(node: ESTree.ForStatement, state: State): void {
  printIndent(state);
  printSpaceBeforeIdentifier(state);

  writeWithMap(state, "for (", CAT_OTHER, node.start, node.end, node);

  const { init } = node;
  if (init != null) {
    if (init.type === "VariableDeclaration") {
      printVariableDeclaration(init, state, CTX_FORBID_IN);
      if (COMMENTS && init.comment) printTrailing(init.comment.trailing, state);
    } else {
      printExpression(init, state, PREC_LOWEST, CTX_FORBID_IN);
    }
  }

  const { test, update } = node;
  if (test != null) {
    write(state, "; ", CAT_OTHER);
    printExpression(test, state, PREC_LOWEST, CTX_NONE);
  } else {
    write(state, ";", CAT_OTHER);
  }

  if (update != null) {
    write(state, "; ", CAT_OTHER);
    printExpression(update, state, PREC_LOWEST, CTX_NONE);
    write(state, ")", CAT_CLOSE_BRACKET);
  } else {
    write(state, ";)", CAT_CLOSE_BRACKET);
  }

  printBody(node.body, state);
}

/**
 * The left side is either a declaration or an assignment target. A declaration prints with `CTX_FORBID_IN`,
 * so an `in` inside its initializer parenthesizes itself instead of ending the head early.
 *
 * @param node - For-in statement
 * @param state - Printer state
 */
function printForInStatement(node: ESTree.ForInStatement, state: State): void {
  printIndent(state);
  printSpaceBeforeIdentifier(state);

  writeWithMap(state, "for (", CAT_OTHER, node.start, node.end, node);

  const { left } = node;
  if (left.type === "VariableDeclaration") {
    printVariableDeclaration(left, state, CTX_FORBID_IN);
    if (COMMENTS && left.comment) printTrailing(left.comment.trailing, state);
  } else {
    printAssignmentTarget(left, state);
  }

  write(state, " in ", CAT_OTHER);
  printExpression(node.right, state, PREC_LOWEST, CTX_NONE);
  write(state, ")", CAT_CLOSE_BRACKET);

  printBody(node.body, state);
}

/**
 * Two targets have to be parenthesized in a `for-of` head - one beginning with `let`,
 * which would read as a declaration, and a bare `async` in a loop without `await`,
 * which would start `async of => {}`.
 *
 * Nothing here needs `CTX_FORBID_IN`, unlike the `for` and `for-in` heads, and the right side
 * prints at `PREC_COMMA` so a sequence takes parens.
 *
 * @param node - For-of statement
 * @param state - Printer state
 */
function printForOfStatement(node: ESTree.ForOfStatement, state: State): void {
  printIndent(state);
  printSpaceBeforeIdentifier(state);

  const isNotAwait = node.await !== true;
  writeWithMap(state, isNotAwait ? "for (" : "for await (", CAT_OTHER, node.start, node.end, node);

  const { left } = node;
  const leftType = left.type;
  if (leftType === "VariableDeclaration") {
    printVariableDeclaration(left, state, CTX_NONE);
    if (COMMENTS && left.comment) printTrailing(left.comment.trailing, state);
  } else {
    const wrap = forOfHeadNeedsWrapping(left, leftType, isNotAwait);

    if (wrap) write(state, "(", CAT_OTHER);
    printAssignmentTarget(left, state);
    if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
  }

  write(state, " of ", CAT_OTHER);
  printExpression(node.right, state, PREC_COMMA, CTX_NONE);
  write(state, ")", CAT_CLOSE_BRACKET);

  printBody(node.body, state);
}

/**
 * Returns `true` if `left` needs wrapping in parentheses.
 *
 * This is the case if either:
 * 1. The leading token when printing `left` would be `let`.
 * 2. `left` is an identifier `async` and `wrapAsync` is `true`.
 *
 * `leftType` must be the `type` of `left`.
 *
 * The restriction for `let` is on the first token of the head rather than on the target as a whole,
 * so this follows the expression that prints first through members, calls, tags, and transparent wrappers.
 *
 * @param left - Left side of the `for of` head
 * @param leftType - `left.type`
 * @param wrapAsync - `true` if a bare `async` needs wrapping, which it does unless the loop is `for await`
 */
function forOfHeadNeedsWrapping(
  left: ESTree.AssignmentTarget | ESTree.Expression,
  leftType: (ESTree.AssignmentTarget | ESTree.Expression)["type"],
  wrapAsync: boolean,
): boolean {
  debugAssert(leftType === left.type, "`leftType` must equal `left.type`");

  for (;;) {
    switch (leftType) {
      case "Identifier": {
        const leftName = (left as ESTree.IdentifierReference).name;
        return leftName === "let" || (wrapAsync && leftName === "async");
      }
      case "MemberExpression": {
        typeAssertIs<ESTree.MemberExpression>(left);
        const computed = left.computed === true;
        left = left.object;
        leftType = left.type;
        if (computed && isLetIdentifier(left, leftType)) return false;
        wrapAsync = false;
        continue;
      }
      case "CallExpression":
        left = (left as ESTree.CallExpression).callee;
        break;
      case "TaggedTemplateExpression":
        left = (left as ESTree.TaggedTemplateExpression).tag;
        break;
      /* IF TS */
      case "TSNonNullExpression":
        left = (left as ESTree.TSNonNullExpression).expression;
        break;
      /* END_IF */
      case "ParenthesizedExpression":
        left = (left as ESTree.ParenthesizedExpression).expression;
        leftType = left.type;
        continue;
      default:
        return false;
    }
    leftType = left.type;
    wrapAsync = false;
  }
}

/**
 * A statement in body position - an `if` branch, a loop or `with` body, a label's statement,
 * or a lone `case` statement.
 *
 * A block is attached with a space and closed with a newline, an empty statement collapses to `;`,
 * and anything else sets `pendingIndentAsSpace`, so its indent prints as a single space and it stays
 * on the current line.
 *
 * @param stmt - Statement
 * @param state - Printer state
 */
function printBody(stmt: ESTree.Statement, state: State): void {
  const stmtType = stmt.type;
  if (stmtType === "BlockStatement") {
    write(state, " ", CAT_OTHER);
    printBlockStatement(stmt, state);
    write(state, "\n", CAT_OTHER);
  } else if (stmtType === "EmptyStatement") {
    if (COMMENTS && stmt.comment?.leading.length) {
      state.pendingIndentAsSpace = true;
      printStatementLeading(stmt.comment, state);
      printIndent(state);
    }
    write(state, ";\n", CAT_OTHER);
    if (COMMENTS && stmt.comment) printStandalone(stmt.comment.trailing, state);
  } else {
    state.pendingIndentAsSpace = true;
    printStatement(stmt, state);
  }
}
