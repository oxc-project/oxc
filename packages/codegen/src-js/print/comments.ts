import {
  CAT_OTHER,
  CAT_REGEX_SLASH,
  CAT_START_OF_DEFAULT_EXPORT,
  CAT_START_OF_ARROW_EXPR,
} from "./categories.ts";
import { printIndent } from "./indent.ts";
import { escapeScriptCloseTag } from "./string.ts";
import { write } from "./write.ts";

import type { State } from "../state.ts";
import type { Comments, Expression, Node, NodeComment } from "../../../../npm/oxc-types/types.d.ts";

type Group = NodeComment[];

// A printer may visit an owner through several paths (e.g. an expression used as
// an argument). Consume slots per print, leaving the caller's AST untouched.
export function collectComments(node: Node, state: State): void {
  const pending = new Set<Group>();
  state.pendingComments = pending;
  const stack = [node];
  while (stack.length > 0) {
    const current = stack.pop()!;
    if (current.comment) {
      const { leading, trailing, dangling } = current.comment;
      if (leading.length) {
        const groups = splitAnnotations(current, leading);
        if (groups) {
          (state.annotatedGroups ??= new Map()).set(leading, groups);
          if (groups.leading.length) pending.add(groups.leading);
          pending.add(groups.annotations);
        } else pending.add(leading);
      }
      if (trailing.length) pending.add(trailing);
      if (dangling.length) pending.add(dangling);
    }
    for (const key of Object.keys(current)) {
      if (key === "parent" || key === "comment") continue;
      const child: unknown = current[key as keyof Node];
      if (Array.isArray(child)) {
        for (const item of child) if (item?.type) stack.push(item);
      } else if (child && typeof child === "object" && "type" in child) {
        stack.push(child as Node);
      }
    }
  }
}

// A parent may print a child's leading comments before opening parentheses.
// Keep annotations with their target, without changing the caller's AST.
function splitAnnotations(
  node: Node,
  comments: Group,
): { leading: Group; annotations: Group } | undefined {
  let marker;
  switch (node.type) {
    case "CallExpression":
    case "NewExpression":
      marker = /^\s*[@#]__PURE__/u;
      break;
    case "FunctionExpression":
    case "ArrowFunctionExpression":
    case "FunctionDeclaration":
      marker = /^\s*[@#]__NO_SIDE_EFFECTS__/u;
      break;
    default:
      return;
  }
  const first = comments.findIndex((comment) => marker.test(comment.value));
  if (first < 0) return;
  const leading = comments.slice(0, first);
  const annotations = [comments[first]];
  for (let i = first + 1; i < comments.length; i++) {
    const comment = comments[i];
    if (marker.test(comment.value)) annotations.push(comment);
    else leading.push(comment);
  }
  return { leading, annotations };
}

// Keep comments even on children omitted by a shorthand or another ESTree normalization.
export function printRemainingComments(state: State): void {
  const pending = state.pendingComments;
  if (!pending?.size) return;
  const comments = Array.from(pending)
    .flat()
    .sort((a, b) => a.start - b.start);
  for (const comment of comments) {
    printIndent(state);
    printComment(comment, state, true);
  }
}

function take(group: Group | undefined, state: State): Group | undefined {
  if (!group?.length) return;
  if (state.pendingComments) {
    const pending = state.annotatedGroups?.get(group)?.leading ?? group;
    return state.pendingComments.delete(pending) ? pending : undefined;
  }
  // A hand-built root can omit `comment` even when some descendants have it.
  const printed = (state.printedComments ??= new Set<Group>());
  if (printed.has(group)) return;
  printed.add(group);
  return group;
}

// ESTree flattens several Rust owners into one node. Split their dangling
// comments around the child that still has a source position.
export function splitComments(group: Group, offset: number, state: State): [Group, Group] {
  const index = group.findIndex((comment) => comment.start >= offset);
  if (index === -1) return [group, []];
  if (index === 0) return [[], group];
  if (!take(group, state)) return [[], []];
  const before = group.slice(0, index);
  const after = group.slice(index);
  state.pendingComments?.add(before);
  state.pendingComments?.add(after);
  return [before, after];
}

export function isNoInline(group: Group | undefined): boolean {
  return group?.length === 1 && /^\s*[@#]__NOINLINE__\s*$/u.test(group[0].value);
}

export function printNoInline(group: Group, state: State): void {
  if (!take(group, state)) return;
  const { last } = state;
  if (containsLineBreak(group[0])) write(state, "/* @__NOINLINE__ */ ", CAT_OTHER);
  else {
    printComment(group[0], state, false);
    write(state, " ", CAT_OTHER);
  }
  if (last >= CAT_START_OF_DEFAULT_EXPORT && last <= CAT_START_OF_ARROW_EXPR) state.last = last;
}

export function hasOuterComments(node: Node): boolean {
  const comments = node.comment;
  return !!comments && (comments.leading.length > 0 || comments.trailing.length > 0);
}

const LINE_BREAK = /\r\n|[\n\r\u2028\u2029]/u;

function printComment(comment: NodeComment, state: State, newline: boolean, midLine = false): void {
  const { value } = comment;
  if (comment.type === "Line") {
    // HTML close comments are only valid at line start. After another token use //.
    const width = comment.end - comment.start - value.length;
    const prefix = width === 4 ? "<!--" : width === 3 && !midLine ? "-->" : "//";
    write(state, prefix + escapeScriptCloseTag(value) + "\n", CAT_OTHER);
    return;
  }
  let text = escapeScriptCloseTag("/*" + value + "*/");
  if (LINE_BREAK.test(text)) {
    const indent = "\n" + state.indentString.repeat(state.indentLevel);
    text = text
      .split(LINE_BREAK)
      .map((line) => line.trimStart())
      .join(indent);
  }
  if (newline) write(state, text + "\n", CAT_OTHER);
  else write(state, text, CAT_REGEX_SLASH);
}

export function containsLineBreak(comment: NodeComment): boolean {
  return comment.type === "Line" || LINE_BREAK.test(comment.value);
}

// Offsets are UTF-16 indices into the original source. Only inspect whitespace
// immediately adjacent to this comment, so neighboring comments stay independent.
function adjacentLineBreak(source: string | null, index: number, step: number): boolean {
  if (!source) return false;
  for (; index >= 0 && index < source.length; index += step) {
    const char = source.charCodeAt(index);
    if (char === 32 || char === 9) continue;
    if (char === 10 || char === 13 || char === 0x2028 || char === 0x2029) return true;
    if (!/\s/u.test(source[index])) return false;
  }
  return false;
}

export function startsOnNewLine(comment: NodeComment, state: State): boolean {
  return adjacentLineBreak(state.sourceText, comment.start - 1, -1);
}

function breaksAfter(comment: NodeComment, state: State): boolean {
  return comment.type === "Line" || adjacentLineBreak(state.sourceText, comment.end, 1);
}

function breaksBefore(comment: NodeComment, state: State): boolean {
  return startsOnNewLine(comment, state) || /^!|@license|@preserve/u.test(comment.value);
}

function printGroup(group: Group, state: State): boolean {
  let midLine = false;
  for (let i = 0; i < group.length; i++) {
    const comment = group[i];
    const more = i + 1 < group.length;
    const newline = breaksAfter(comment, state) || (more && breaksBefore(group[i + 1], state));
    printComment(comment, state, newline, midLine);
    midLine = !newline;
    if (!more) return newline;
    if (newline) printIndent(state);
    else write(state, " ", CAT_OTHER);
  }
  return false;
}

export function printStandalone(group: Group | undefined, state: State): void {
  const comments = take(group, state);
  if (!comments) return;
  for (const comment of comments) {
    printIndent(state);
    printComment(comment, state, true);
  }
}

export function printStatementLeading(
  comments: Comments,
  state: State,
  includeDangling = false,
): void {
  let leading = take(comments.leading, state);
  if (includeDangling) {
    const dangling = take(comments.dangling, state);
    if (dangling) leading = leading ? leading.concat(dangling) : dangling;
  }
  if (leading) {
    if (
      state.pendingIndentAsSpace
      && (startsOnNewLine(leading[0], state)
        || leading.some((comment) => breaksAfter(comment, state)))
    ) {
      state.pendingIndentAsSpace = false;
      write(state, "\n", CAT_OTHER);
    }
    printIndent(state);
    state.pendingIndentAsSpace = !printGroup(leading, state);
  }
  printStandalone(state.annotatedGroups?.get(comments.leading)?.annotations, state);
}

export function hasPending(group: Group | undefined, state: State): boolean {
  return (
    !!group?.length
    && (state.pendingComments
      ? state.pendingComments.has(state.annotatedGroups?.get(group)?.leading ?? group)
      : !state.printedComments?.has(group))
  );
}

function startsNewLine(group: Group, state: State): boolean {
  if (startsOnNewLine(group[0], state)) return true;
  let onlyKeys = true;
  for (let i = 0; i < group.length; i++) {
    const comment = group[i];
    if (onlyKeys && !/^\s*[@#]__KEY__\s*$/u.test(comment.value)) onlyKeys = false;
    if (
      breaksAfter(comment, state)
      || (i + 1 < group.length && breaksBefore(group[i + 1], state))
    ) {
      return !onlyKeys;
    }
  }
  return false;
}

export const RESTRICTED_WRAPPED = -2;

// Only the first token can trigger ASI. A callee or left operand may have
// already opened its own parentheses by the time we reach the comment.
function protectRestrictedArgument(state: State): void {
  if (state.restrictedStart === state.spilledOutputLength + state.output.length) {
    write(state, "(", CAT_OTHER);
    state.restrictedStart = RESTRICTED_WRAPPED;
  }
}

function printInlineGroup(
  group: Group,
  state: State,
  lineStart: boolean,
  space = false,
  indentAfter = true,
): void {
  protectRestrictedArgument(state);
  if (!lineStart && startsNewLine(group, state)) {
    write(state, "\n", CAT_OTHER);
    printIndent(state);
  } else if (space) write(state, " ", CAT_OTHER);
  if (!printGroup(group, state)) write(state, " ", CAT_OTHER);
  else if (indentAfter) printIndent(state);
}

// Elisions are null in ESTree. Walk the array's dangling group once, using
// the next element's span to bound each hole. printTrailing consumes the rest.
export function printElision(
  group: Group,
  start: number,
  next: { start: number } | null | undefined,
  state: State,
  multiline: boolean,
): number {
  if (next === null || !hasPending(group, state)) return start;
  const offset = next?.start ?? Infinity;
  let end = start;
  while (end < group.length && group[end].start < offset) end++;
  if (end > start) printInlineGroup(group.slice(start, end), state, multiline);
  return end;
}

export function printBefore(group: Group, state: State, lineStart = false, next?: Group): void {
  const leading = take(group, state);
  const following = take(next, state);
  const combined = leading && following ? leading.concat(following) : leading || following;
  if (combined) printInlineGroup(combined, state, lineStart);
}

// A layout break after `async`, `break` or `continue` can change the grammar.
// Only a line comment itself requires a newline here.
export function printBeforeToken(group: Group, state: State): void {
  const comments = take(group, state);
  if (!comments) return;
  for (const comment of comments) {
    printComment(comment, state, false);
    if (comment.type === "Line") printIndent(state);
    else write(state, " ", CAT_OTHER);
  }
}

// Leading comments on transparent parentheses and on their operand form one
// group. Parenthesized functions keep their own leading comments inside the parens.
export function printExpressionComments(
  node: Expression,
  state: State,
  initial?: Group,
  space = false,
): void {
  let group = take(initial, state);
  for (;;) {
    const leading = take(node.comment?.leading, state);
    if (leading) group = group ? group.concat(leading) : leading;
    if (node.type !== "ParenthesizedExpression") break;
    node = node.expression;
    if (node.type === "ArrowFunctionExpression" || node.type === "FunctionExpression") break;
  }
  if (group) printInlineGroup(group, state, false, space);
  else if (space) write(state, " ", CAT_OTHER);
}

export function printAnnotation(group: Group, state: State): void {
  const annotation = take(group, state);
  if (!annotation) return;
  const { last } = state;
  if (annotation.some(containsLineBreak)) protectRestrictedArgument(state);
  for (const comment of annotation) {
    printComment(comment, state, false);
    if (comment.type !== "Line") write(state, " ", CAT_OTHER);
  }
  if (last >= CAT_START_OF_DEFAULT_EXPORT && last <= CAT_START_OF_ARROW_EXPR) state.last = last;
}

export function printLeading(
  comments: Comments,
  state: State,
  lineStart = false,
  indentAfter = true,
): void {
  const { last } = state;
  const leading = take(comments.leading, state);
  if (leading) printInlineGroup(leading, state, lineStart, false, indentAfter);
  // Comments aren't the first token of a statement, arrow body or default export.
  if (last >= CAT_START_OF_DEFAULT_EXPORT && last <= CAT_START_OF_ARROW_EXPR) state.last = last;
}

export function endsWithLine(group: Group | undefined): boolean {
  return group?.at(-1)?.type === "Line";
}

export function printAfterToken(group: Group, state: State): void {
  if (group.length && startsOnNewLine(group[0], state)) printDangling(group, state);
  else printTrailing(group, state);
}

export function printTrailing(
  group: Group | undefined,
  state: State,
  indent = true,
  start = 0,
): void {
  const trailing = take(group, state);
  if (!trailing) return;
  let newLine = false;
  for (let i = start; i < trailing.length; i++) {
    const comment = trailing[i];
    if (newLine) printIndent(state);
    else write(state, " ", CAT_OTHER);
    printComment(comment, state, false, !newLine);
    newLine = comment.type === "Line";
  }
  if (indent && newLine) printIndent(state);
}

export function printDangling(
  group: Group | undefined,
  state: State,
  block = false,
  indentAfter = true,
): void {
  const dangling = take(group, state);
  if (!dangling) return;
  const multiline =
    startsOnNewLine(dangling[0], state) || dangling.some((comment) => breaksAfter(comment, state));
  if (multiline) {
    write(state, "\n", CAT_OTHER);
    if (block) state.indentLevel++;
    printIndent(state);
  }
  const newline = printGroup(dangling, state);
  if (multiline && block) state.indentLevel--;
  if (newline && indentAfter) printIndent(state);
}

export function printProgramComments(comments: Comments, state: State): void {
  printStatementLeading(comments, state);
  const group = take(comments.dangling, state);
  if (group) {
    printIndent(state);
    printGroup(group, state);
  }
}

// Rust puts the comma before a final line comment so it cannot be swallowed.
export function printArgumentEnd(group: Group | undefined, state: State, last: boolean): void {
  const trailing = take(group, state);
  let comma = !last;
  if (trailing) {
    for (const comment of trailing) {
      if (last) {
        write(state, "\n", CAT_OTHER);
        printIndent(state);
      } else if (comment.type === "Line" && comma) {
        write(state, ", ", CAT_OTHER);
        comma = false;
      } else write(state, " ", CAT_OTHER);
      printComment(comment, state, false);
    }
    if (trailing[trailing.length - 1].type === "Line") return;
  }
  write(state, comma ? ",\n" : "\n", CAT_OTHER);
}
