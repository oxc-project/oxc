/**
 * Parses disable/enable directive comments (e.g., `eslint-disable`, `oxlint-enable`).
 *
 * Supported patterns match either:
 * - ESLint: `eslint-disable`, `eslint-disable-line`, `eslint-disable-next-line`, `eslint-enable`
 * - Oxlint: `oxlint-disable`, `oxlint-disable-line`, `oxlint-disable-next-line`, `oxlint-enable`
 *
 * The pattern matching mirrors the Rust implementation in
 * `crates/oxc_linter/src/disable_directives.rs` (`match_directive` and
 * `collect_rule_names`). This ensures consistent behavior between the Rust
 * linter and JS plugins.
 *
 * Unlike ESLint, which reports `eslint-disable-line` comments spanning multiple
 * lines as problems and ignores them, a spanning `disable-line` comment is
 * returned as a directive here, because the Rust linter applies it.
 *
 * @see <https://oxc.rs/docs/guide/usage/linter/ignore-comments.html#inline-ignore-comments>
 */

import { Comment } from "./comments";
import { getAllComments } from "./comments_methods";
import { Location } from "./location";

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

// Captures the whole directive label (e.g. `oxlint-disable-line`) and its type (`disable-line`)
const LABEL_PATTERN = /^\s*((?:eslint|oxlint)-(disable(?:(?:-next)?-line)?|enable))(?:\s|$)/u;
// Matches the description separator: two or more sequential `-`s, regardless of
// surrounding whitespace, or a single `-` surrounded by whitespace. Mirrors
// `collect_rule_names` in the Rust implementation. Labels never contain `--`,
// so this cannot match inside the label matched by `LABEL_PATTERN`.
const JUSTIFICATION_SEP_PATTERN = /(?<=\s)-(?=\s)|-{2,}/u;

export function getDisableDirectives(): { problems: Problem[]; directives: Directive[] } {
  const problems: Problem[] = [];
  const directives: Directive[] = [];

  const comments = getAllComments();

  // Skip `Shebang` comment
  let i = comments.length > 0 && comments[0].type === "Shebang" ? 1 : 0;

  for (; i < comments.length; i++) {
    const comment = comments[i];

    const text = comment.value.trimStart();

    const match = LABEL_PATTERN.exec(text);
    if (match === null) continue;

    const type = match[2] as DirectiveType;

    const sepMatch = JUSTIFICATION_SEP_PATTERN.exec(text);

    const value =
      sepMatch === null
        ? text.slice(match[0].length).trim()
        : text.slice(match[0].length, sepMatch.index).trim();
    const justification =
      sepMatch === null ? "" : text.slice(sepMatch.index + sepMatch[0].length).trim();

    directives.push({ type, node: comment, value, justification });
  }

  return { problems, directives };
}
