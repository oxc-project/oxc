/**
 * Parses disable/enable directive comments (e.g., `eslint-disable`, `oxlint-enable`).
 *
 * Supported patterns match either:
 * - ESLint: `eslint-disable`, `eslint-disable-line`, `eslint-disable-next-line`, `eslint-enable`
 * - Oxlint: `oxlint-disable`, `oxlint-disable-line`, `oxlint-disable-next-line`, `oxlint-enable`
 *
 * The pattern matching mirrors the Rust implementation in
 * `crates/oxc_linter/src/disable_directives.rs` (`match_directive` and `collect_rule_names`).
 * This ensures consistent behavior between the Rust linter and JS plugins.
 *
 * @see <https://oxc.rs/docs/guide/usage/linter/ignore-comments.html#inline-ignore-comments>
 */

import { getAllComments } from "./comments_methods.ts";

import type { Comment } from "./comments.ts";
import type { Location } from "./location.ts";

interface Problem {
  ruleId: string | null;
  message: string;
  loc: Location;
}

type DirectiveType = "disable" | "enable" | "disable-line" | "disable-next-line";

interface Directive {
  type: DirectiveType;
  node: Comment;
  value: string;
  justification: string;
}

// Rust's `char::is_whitespace` includes U+0085 and excludes U+FEFF, unlike JS `\s` and `trim`.
// Keep the space after the label for rule-less single-hyphen justifications.
const LABEL_PATTERN =
  /^\p{White_Space}*(?:eslint|oxlint)-(disable(?:(?:-next)?-line)?|enable)(?=\p{White_Space}|$)/u;
const JUSTIFICATION_SEP_PATTERN = /-{2,}|\p{White_Space}-\p{White_Space}/u;
const WHITE_SPACE = /\p{White_Space}/u;

function trimWhitespace(text: string): string {
  let start = 0;
  let end = text.length;
  while (start < end && WHITE_SPACE.test(text[start])) start++;
  while (end > start && WHITE_SPACE.test(text[end - 1])) end--;
  return text.slice(start, end);
}

export function getDisableDirectives(): { problems: Problem[]; directives: Directive[] } {
  const directives: Directive[] = [];

  const comments = getAllComments();

  // Skip `Shebang` comment
  let i = comments.length > 0 && comments[0].type === "Shebang" ? 1 : 0;

  for (; i < comments.length; i++) {
    const comment = comments[i];

    const match = LABEL_PATTERN.exec(comment.value);
    if (match === null) continue;

    const type = match[1] as DirectiveType;
    const rest = comment.value.slice(match[0].length);
    const sep = JUSTIFICATION_SEP_PATTERN.exec(rest);
    const value = trimWhitespace(sep === null ? rest : rest.slice(0, sep.index));
    const justification = sep === null ? "" : trimWhitespace(rest.slice(sep.index + sep[0].length));

    // Oxlint applies `disable-line` even when a block comment spans multiple lines.
    directives.push({ type, node: comment, value, justification });
  }

  return { problems: [], directives };
}
