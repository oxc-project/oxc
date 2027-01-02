// Functions.

import { printIdentifier } from "./identifier.ts";
import { printBefore, printDangling, printLeading, printTrailing } from "./comments.ts";
import { debugAssert, typeAssertIs } from "../asserts.ts";
import { printBindingPattern } from "./binding_pattern.ts";
import { CAT_CLOSE_BRACKET, CAT_IDENT, CAT_OTHER, CAT_START_OF_STMT } from "./categories.ts";
import {
  debugAssertLastFresh,
  markMapStart,
  write,
  writeNoLast,
  writeWithMap,
  writeWithMapEnd,
  writeWithMapNoLast,
} from "./write.ts";
import { printDecorators } from "./class.ts";
import { printSpaceBeforeIdentifier } from "./space.ts";
import { printIndent } from "./indent.ts";
import { printDirectivesAndStatements } from "./statement.ts";
import { printTypeAnnotation, printTypeParameters } from "./typescript.ts";

import type { State } from "../state.ts";
import type * as ESTree from "../../../../npm/oxc-types/types.d.ts";

/**
 * The keywords a named function begins with, indexed as described in `printFunction`.
 *
 * Each ends with a space, which separates it from the name.
 * After `*` the space is not needed, but matches `oxc_codegen`'s style.
 *
 * Only TS builds include the `declare` forms.
 */
const NAMED_FUNCTION_PREFIXES = TS
  ? [
      "function ",
      "async function ",
      "function* ",
      "async function* ",
      "declare function ",
      "declare async function ",
      "declare function* ",
      "declare async function* ",
    ]
  : ["function ", "async function ", "function* ", "async function* "];

/**
 * The keywords an anonymous function begins with, indexed as described in `printFunction`.
 *
 * No trailing space is needed. The generator forms have one after `*` anyway, to match `oxc_codegen`'s style.
 *
 * Only TS builds include the `declare` forms.
 */
const ANONYMOUS_FUNCTION_PREFIXES = TS
  ? [
      "function",
      "async function",
      "function* ",
      "async function* ",
      "declare function",
      "declare async function",
      "declare function* ",
      "declare async function* ",
    ]
  : ["function", "async function", "function* ", "async function* "];

/**
 * Print a function declaration or expression, from `async` through to the closing brace of its body.
 *
 * A function expression is parenthesized where the statement or an `export default` starts with it,
 * since it would otherwise be read as a declaration.
 *
 * @param node - Function
 * @param state - Printer state
 */
export function printFunction(node: ESTree.Function, state: State): void {
  let wrap = false;
  if (node.type === "FunctionExpression") {
    debugAssertLastFresh(state);
    // `CAT_START_OF_STMT` or `CAT_START_OF_DEFAULT_EXPORT`, which are adjacent - see `categories.ts`
    wrap = (state.last | 1) === CAT_START_OF_STMT;
  }

  if (wrap) {
    writeNoLast(state, "(");
  } else {
    printSpaceBeforeIdentifier(state);
  }

  // Map the first keyword. Write the whole prefix at once.
  //
  // The string comes from a table, rather than from testing each flag in turn.
  // Real code mixes `async` and plain functions freely, so a branch on `async` would often be mispredicted.
  // Bit 0 of the index is `async`, bit 1 is generator, and bit 2 is `declare` (TS builds only).
  //
  // V8 compiles each `flag === true` to a single compare against the `true` object, with no branch.
  // Any value other than `true` (e.g. `null` or `undefined`) counts as `false`.
  const generator = node.generator === true;
  const prefixIndex = TS
    ? ((node.async === true) as unknown as number)
      | (((generator === true) as unknown as number) << 1)
      | (((node.declare === true) as unknown as number) << 2)
    : ((node.async === true) as unknown as number)
      | (((generator === true) as unknown as number) << 1);

  const { id } = node;
  if (id != null) {
    markMapStart(state, node.start, node.end, node);
    writeNoLast(state, NAMED_FUNCTION_PREFIXES[prefixIndex]);
    printIdentifier(id, state);
  } else {
    writeWithMap(
      state,
      ANONYMOUS_FUNCTION_PREFIXES[prefixIndex],
      // Only the generator prefixes end with a space
      generator === true ? CAT_OTHER : CAT_IDENT,
      node.start,
      node.end,
      node,
    );
  }

  if (TS) printTypeParameters(node.typeParameters, state);

  printParenParams(node.params, state, COMMENTS ? node.comment : undefined);

  if (TS && node.returnType != null) printTypeAnnotation(node.returnType, state);

  if (node.body != null) {
    write(state, " ", CAT_OTHER);
    printFunctionBody(node.body, state);
  } else {
    write(state, ";", CAT_OTHER);
  }

  if (wrap) write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * Print a parameter list in parentheses.
 *
 * ESTree merges dangling comments on modifiers, method keys and parameter lists.
 * Keep them inside the parentheses. Transforms can remap node spans independently
 * of comments, and a newline between `declare` and `function` breaks the declaration.
 *
 * @param params - Parameters
 * @param state - Printer state
 */
export function printParenParams(
  params: ESTree.ParamPattern[],
  state: State,
  comments?: ESTree.Comments | null,
): void {
  // `(params)`, as a single write when there are none
  if (params.length === 0 && (!COMMENTS || !comments?.dangling.length)) {
    write(state, "()", CAT_CLOSE_BRACKET);
    return;
  }

  write(state, "(", CAT_OTHER);
  printParams(params, state);
  if (COMMENTS && comments) {
    if (params.length === 0) printDangling(comments.dangling, state);
    else printTrailing(comments.dangling, state);
  }
  write(state, ")", CAT_CLOSE_BRACKET);
}

/**
 * Print the parameters themselves, without the parentheses around them.
 *
 * TypeScript parameter properties carry the modifiers which make them a property as well as a
 * parameter, and decorators can appear on either kind.
 *
 * @param params - Parameters
 * @param state - Printer state
 */
function printParams(params: ESTree.ParamPattern[], state: State): void {
  debugAssertLastFresh(state);
  debugAssert(state.last === CAT_OTHER && state.lastCharWritten === "(");

  const { length } = params;
  for (let i = 0; i < length; i++) {
    if (i > 0) write(state, ", ", CAT_OTHER);

    const param = params[i];
    if (COMMENTS && param.comment) printLeading(param.comment, state);
    // In TS builds `param` can be any of several node types, so its `type` is a megamorphic load.
    // Read it only once, and avoid reading it at all in JS builds.
    const paramType = TS ? param.type : null;

    // Oxc stores TypeScript's special `this` parameter separately from formal parameters
    // and prints it without a source mapping
    if (TS && paramType === "Identifier") {
      typeAssertIs<ESTree.BindingIdentifier>(param);
      if (param.name === "this") {
        // `printTypeAnnotation` prints `: ` first. On next turn of loop, `, ` is written.
        // Or if this is last param, we return to caller, who immediately writes `)` or `) =>`.
        // In any of these cases, nothing reads `last`, so writing it is redundant.
        writeNoLast(state, "this");
        if (param.typeAnnotation != null) printTypeAnnotation(param.typeAnnotation, state);
        if (COMMENTS && param.comment) printTrailing(param.comment.trailing, state);
        continue;
      }
    }

    const { decorators } = param;
    if (decorators != null && decorators.length > 0) {
      printDecorators(decorators, state);
    } else {
      markMapStart(state, param.start, param.end, param);
    }

    if (TS && paramType === "TSParameterProperty") {
      typeAssertIs<ESTree.TSParameterProperty>(param);

      // * At start of function, last char written was `(`.
      // * On each turn of loop after the first, `, ` is written.
      // * `printDecorators` prints a trailing ` `.
      // * The 3 conditions below all print something ending with ` `.
      // So in all cases, `last` is `CAT_OTHER`. Therefore there's no need to rewrite `last` as `CAT_OTHER`
      // in the 3 conditions below. Set `lastIsStale = false` after so no error in `printBindingPattern`.
      debugAssertLastFresh(state);
      debugAssert(state.last === CAT_OTHER);

      if (param.accessibility != null) {
        writeNoLast(state, param.accessibility);
        writeNoLast(state, " ");
      }

      if (COMMENTS && param.comment) printBefore(param.comment.dangling, state);
      if (param.override) writeNoLast(state, "override ");
      if (param.readonly) writeNoLast(state, "readonly ");

      if (DEBUG) state.lastIsStale = false;

      printBindingPattern(param.parameter, state);
    } else {
      // The `TS &&` above defeats narrowing; `TSParameterProperty` was excluded by the check
      typeAssertIs<Exclude<typeof param, ESTree.TSParameterProperty>>(param);
      if (COMMENTS && param.comment && param.type === "AssignmentPattern") {
        printBefore(param.comment.dangling, state);
      }
      printBindingPattern(param, state);
    }
    if (COMMENTS && param.comment) printTrailing(param.comment.trailing, state);
  }
}

/**
 * Print a function body in braces, empty ones tight.
 *
 * A function body has a directive prologue, so it goes through the same printer as a program does,
 * rather than through the block statement printer.
 *
 * @param body - Function body
 * @param state - Printer state
 */
export function printFunctionBody(body: ESTree.FunctionBody, state: State): void {
  // `body` is a BlockStatement holding directives + statements.
  if (COMMENTS && body.comment) printLeading(body.comment, state);
  const statements = body.body;
  if (statements.length === 0) {
    writeWithMapNoLast(state, "{", body.start, body.end, body);
    if (COMMENTS && body.comment) printDangling(body.comment.dangling, state, true);
    writeWithMapEnd(state, "}", CAT_OTHER, body.start, body.end, body);
    return;
  }

  writeWithMap(state, "{\n", CAT_OTHER, body.start, body.end, body);
  state.indentLevel++;
  printDirectivesAndStatements(statements, state);
  state.indentLevel--;
  printIndent(state);

  writeWithMapEnd(state, "}", CAT_OTHER, body.start, body.end, body);
}

/**
 * Print an arrow function's parameter list along with its `=>`.
 *
 * Oxc keeps the parentheses even around a lone parameter, so there is no single-parameter form.
 *
 * @param params - Parameters
 * @param state - Printer state
 */
export function printParenParamsArrow(
  params: ESTree.ParamPattern[],
  state: State,
  comments?: ESTree.Comments | null,
): void {
  // `(params) => `, as a single write when there are none
  if (params.length === 0 && (!COMMENTS || !comments?.dangling.length)) {
    write(state, "() => ", CAT_OTHER);
    return;
  }

  write(state, "(", CAT_OTHER);
  printParams(params, state);
  if (COMMENTS && comments) {
    if (params.length === 0) printDangling(comments.dangling, state);
    else printTrailing(comments.dangling, state);
  }
  write(state, ") => ", CAT_OTHER);
}
