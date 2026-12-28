# Upstream prettier-plugin-jsdoc Bugs

Bugs found in [prettier-plugin-jsdoc](https://github.com/hosseinmd/prettier-plugin-jsdoc) during
real-world repository testing. These cause incorrect Prettier output that oxfmt intentionally
does not replicate.

## 1. HTML comments in description break line wrapping

**Severity**: Medium — produces lines exceeding printWidth

When a JSDoc description contains an HTML comment (e.g. `<!--[-->`), the markdown parser
(`mdast-util-from-markdown`) creates a block-level `html` AST node instead of keeping it inline.
The plugin's stringifier returns block-level `html` nodes raw via `mdAst.value` without running
any wrapping logic, producing lines that exceed printWidth.

**Root cause**: In `descriptionFormatter.ts`, the `stringyfy` function handles `paragraph` nodes
with wrapping logic, but block-level `html` nodes bypass this entirely — they're returned as-is
from `stringifyASTWithoutChildren` (line ~211).

**Example** (from svelte `packages/svelte/src/internal/client/dom/hydration.js`):

```js
// Input (two lines, fits within printWidth=100):
/**
 * The node that is currently being hydrated. This starts out as the first node inside the opening
 * <!--[--> comment, and updates each time a component calls `$.child(...)` or `$.sibling(...)`.
 */

// prettier-plugin-jsdoc output (191 chars, exceeds printWidth=100):
/**
 * The node that is currently being hydrated. This starts out as the first node inside the opening<!--[--> comment, and updates each time a component calls `$.child(...)` or `$.sibling(...)`.
 */
```

**Trigger**: A `\n` before `<!--` in the description text (after `comment-parser` strips `* `
prefixes) causes `fromMarkdown()` to parse it as a block-level HTML node rather than inline HTML
within a paragraph.

**Found in**: svelte (hydration.js)

## 2. Em-dash + backtick-code parsed as markdown list

**Severity**: High — corrupts description text

When a description line ends with an em-dash (`—`) followed by backtick-quoted code containing
`+ b`, the plugin's markdown parser interprets the wrapped continuation as a list item, corrupting
the text.

**Example** (from svelte, found in previous test run with Prettier 3.2.4):

```js
// Input:
/**
 * Wraps an `await` expression ... reapplied afterwards — `await a
 * + b` becomes `(await $.save(a))() + b`
 */

// prettier-plugin-jsdoc output (corrupted):
/**
 * Wraps an `await` expression ... reapplied afterwards — `await
 * a
 *
 * - B`becomes`(await $.save(a))() + b`
 */
```

**Note**: This was fixed in prettier-plugin-jsdoc between versions — not reproducible with v1.8.0.

**Found in**: svelte (async.js, context.js)

## 3. Extra whitespace in types not normalized

**Severity**: Low — cosmetic

The plugin preserves extra whitespace inside JSDoc type expressions (e.g. double spaces in union
types). A formatter should normalize these.

**Example** (from svelte `packages/svelte/src/compiler/phases/nodes.js`):

```js
// Input (double space before AST.SvelteComponent):
/**
 * @returns {node is AST.Component |  AST.SvelteComponent | AST.SvelteSelf}
 */

// prettier-plugin-jsdoc output (preserves double space):
/**
 * @returns {node is AST.Component |  AST.SvelteComponent | AST.SvelteSelf}
 */

// oxfmt output (normalizes to single space):
/**
 * @returns {node is AST.Component | AST.SvelteComponent | AST.SvelteSelf}
 */
```

**Root cause**: The plugin does not normalize whitespace inside `{...}` type expressions.

**Found in**: svelte (nodes.js)

## 4. `{@link}` placeholder width off-by-one causes lines to exceed printWidth

**Severity**: Low — lines exceed printWidth by 1 character

When wrapping description text containing `{@link ...}` tags, the plugin replaces them with
underscore placeholders for width calculation. The placeholder collapses the space between the
tag name and the link content (`{@link Converter}` → `{@link_________}`), making it 1 character
shorter than the original token. Lines that barely fit with the placeholder exceed printWidth by 1
after the original `{@link}` tag is restored.

**Root cause**: In `descriptionFormatter.ts`, the replacement regex
`/{@(link|linkcode|linkplain)[\s](([^{}])*)}/g` strips the space between the tag keyword and the
content, replacing it with underscores that start immediately after the tag name. The placeholder
is `{@<tag><underscores>}` (1 char shorter than original `{@<tag> <content>}`).

**Example** (from typedoc `src/lib/application.ts`):

```js
// prettier-plugin-jsdoc output (81 chars including " * " prefix, exceeds printWidth=80):
/**
 * This class holds the two main components of TypeDoc, the {@link Converter} and
 * the {@link Renderer}. ...
 */

// oxfmt output (correctly stays within printWidth=80):
/**
 * This class holds the two main components of TypeDoc, the {@link Converter}
 * and the {@link Renderer}. ...
 */
```

**Width breakdown**:

- `{@link Converter}` is 17 characters
- Placeholder `{@link_________}` is 16 characters (space removed)
- Line with placeholder: 77 chars → fits in 80
- After restoration: 78 chars + `*` prefix = 81 → exceeds 80

**Found in**: typedoc (application.ts, converter.ts, renderer.ts, and ~15 other files)

## 5. `{@includeCode}` tag split across lines during wrapping

**Severity**: Medium — breaks inline tag syntax

When wrapping long description lines, the plugin breaks `{@includeCode file#region}` tags across
lines, unlike `{@link}` tags which it correctly keeps atomic. This corrupts the tag syntax.

**Example** (from typedoc `src/test/converter/exports/duplicateRegion.ts`):

```js
// prettier-plugin-jsdoc output (tag broken across lines):
/**
 * {@includeCode
 * duplicateRegion.ts#region}
 */

// oxfmt output (tag kept atomic):
/**
 * {@includeCode duplicateRegion.ts#region}
 */
```

**Root cause**: The plugin's link-protection regex only handles `{@link}`, `{@linkcode}`, and
`{@linkplain}` tags. `{@includeCode}` is not protected, so the markdown wrapping logic treats
its content as normal text and breaks it at word boundaries.

**Found in**: typedoc (duplicateRegion.ts, invalidLineRanges.ts, missingRegion.ts)

## 6. `@default` content not wrapped at printWidth

**Severity**: Low — lines exceed printWidth

When `@default` tag has a blank line followed by prose, the plugin doesn't wrap the prose even
when it exceeds printWidth. The prose line is preserved as-is.

**Example** (from typedoc `src/test/converter/inheritance/inherit-doc.ts`):

```js
// prettier-plugin-jsdoc output (83 chars, exceeds printWidth=80):
/**
 * @default
 *
 * This part of the commentary will not be inherited (this is an abuse of this tag)
 */

// oxfmt output (correctly wraps at 80):
/**
 * @default
 *
 * This part of the commentary will not be inherited (this is an abuse of this
 * tag)
 */
```

**Found in**: typedoc (inherit-doc.ts)

## 7. `@type` name/description split causes inconsistent capitalization

**Severity**: Low — cosmetic, inconsistent behavior

For `@type` tags, comment-parser arbitrarily splits the text after the type into a `name` field
(first word) and `description` field (remaining words). The plugin capitalizes descriptions but
not names, producing inconsistent results where only the second word gets capitalized.

**Root cause**: comment-parser's generic tag parsing always extracts the first word as `name`,
even for `@type` where the entire text is semantically a description. The plugin's `capitalizer()`
is applied to the `description` field but not the `name` field (`stringify.ts:99`).

**Example** (from conformance tests):

```js
// Input:
/** @type {import('eslint').Linter.Config} should be single line */

// prettier-plugin-jsdoc output (inconsistent capitalization):
/** @type {import("eslint").Linter.Config} should Be single line */
// "should" (name) stays lowercase, "be" (description) is capitalized

// oxfmt output (consistent capitalization):
/** @type {import("eslint").Linter.Config} Should be single line */
// Entire text capitalized as description
```

**Found in**: conformance tests (comment-line-strategy 001-004)

## 8. `@description` tag content split to new line

**Severity**: Low — cosmetic

The plugin splits inline `@description` content to a new line with a blank separator, even when
the content would fit on the same line.

**Example** (from conformance tests):

```js
// Input:
/** @description This is a description tag */

// prettier-plugin-jsdoc output (unnecessary split):
/**
 * @description
 *
 * This is a description tag
 */

// oxfmt output (keeps inline):
/** @description This is a description tag */
```

**Found in**: conformance tests (description-tag/002-existing-desc-tag)

## 9. JSON key quoting in `@example`

**Severity**: Low — cosmetic

The plugin parses `@example` content as JSON and re-serializes it, adding quotes around
unquoted object keys. This changes the semantics of the example code.

**Example** (from conformance tests):

```js
// Input:
/**
 * @example { testArr: [1, 2] }
 */

// prettier-plugin-jsdoc output (adds quotes):
/**
 * @example { "testArr": [1, 2] }
 */

// oxfmt output (preserves original):
/**
 * @example { testArr: [1, 2] }
 */
```

**Found in**: conformance tests (keep-unparseable-indent/001-json-example, 004-indent-stripped)

## 10. Lowercase after `@typedef` name and missing type spacing

**Severity**: Medium — incorrect capitalization and spacing

The plugin has two bugs with `@typedef{type}` (no space before brace):

1. It lowercases the first word after the name, misidentifying the sentence boundary.
2. It inserts a space before the brace (`@typedef {type}`), not preserving the original
   no-space format.

**Example** (from conformance tests):

```js
// Input:
/** @typedef{import('...').InitialOptions} name A description */

// prettier-plugin-jsdoc output (wrong):
/** @typedef {import("...").InitialOptions} name a description */
// Adds space before {, lowercases "A" to "a"

// oxfmt output (correct):
/** @typedef{import('...').InitialOptions} name A description */
// Preserves no-space and correct capitalization
```

**Found in**: conformance tests (main/011-bad-defined-name)

## 11. Fenced-code width base ignores the comment prefix, exceeding printWidth in indented comments

**Severity**: Low — fence content in indented comments can exceed printWidth

The plugin formats fenced code (and `@example` bodies) at a flat `printWidth - 4`
(`utils.ts` `formatCode`: `examplePrintWith = printWidth - 4`), without subtracting the
comment's indent or the `*` line prefix. At top level the re-embedded line lands at
`content + 3 <= printWidth - 1`, but for a comment indented by N columns the final line is
`N + 3 + (printWidth - 4)`, exceeding printWidth for any N > 1.

**Root cause**: `formatCode` receives only `printWidth`; the re-embedding indent
(`beginningSpace`) is applied after formatting and never enters the width budget.

**oxfmt behavior**: fences format at `effective width - 4`, where the effective width already
subtracts the comment indent and the `*` prefix — the same base every JS/TS snippet in the
same position uses. Final lines never exceed `printWidth - 4 + prefix`. At top level this is
3 chars narrower than upstream (content 93 vs 96 at printWidth=100); pinned by
`apps/oxfmt/conformance/fixtures/jsdoc/native-fence-width.ts`.

## 12. Wrapping moves list-marker-like words to line starts, breaking idempotency

**Severity**: Medium — `--write` then `--check` fails; with `jsdocLineWrappingStyle: "balance"`
list items can even be duplicated

When prose contains a word that doubles as a markdown block marker (`- 500 per rolling 5 hours -`,
`+ b`, `1.` ...), upstream's wrapping may place it at the start of a wrapped line. The next
format pass re-parses the comment as markdown, now sees a list item interrupting the paragraph
(CommonMark), and reflows the block — so a single pass is not a fixed point.

**Root cause**: `breakDescriptionToLines` wraps purely by width with no awareness of what the
resulting line starts mean to the next markdown parse. Prettier's own markdown printer guards
against this (it never breaks before a word that would gain block meaning at a line start).

**oxfmt behavior**: `wrap_paragraph` never breaks before a block-marker word (`-`, `+`, `*`,
`>`-prefixed, `#`…, `\d+[.)]`/legacy `\d+-`); the word stays glued to the previous line, which
may exceed printWidth by a few characters. Alphabet and trade-off match Prettier's markdown
printer (`shouldPreventBreak`, regex `/^>|^(?:[*+-]|#{1,6}|\d+[).])$/`): any digit count is
guarded (not just `1.`) and `>` matches as a prefix (`>=` at a line start opens a blockquote).
Pinned by `line-wrapping-balance/007-block-marker-not-moved-to-line-start`.

## 13. Description text is written back without escapes, so it can close the comment or change

**Severity**: High — the output can fail to parse (`*/` inside the comment)

The plugin parses descriptions as markdown and writes each text node's parsed value.
That value has the escapes removed (`\*`, `\/`, `\\`) and character references decoded (`&amp;`),
and emphasis is always written `_x_` / `**x**` regardless of its neighbours.

| Description          | Upstream output  | Problem                                                                |
| -------------------- | ---------------- | ---------------------------------------------------------------------- |
| `See __a__/b`        | `See **a**/b`    | `*/` closes the comment                                                |
| `Glob: src/**\/*.js` | `src/**/*.js`    | Same, the author's `\/` is dropped                                     |
| `\*not emphasis\*`   | `*not emphasis*` | Becomes emphasis on the next pass (not idempotent)                     |
| `Multiply a*b*c`     | `a_b_c`          | Intraword `_` is no emphasis, the text changes                         |
| `\\\\`               | `\\`             | One backslash less on every pass (hosseinmd/prettier-plugin-jsdoc#152) |

**Root cause**: `descriptionFormatter.ts` stringifies `text` nodes from `mdAst.value`
(`mdast-util-from-markdown` output) with no escaping, and picks the emphasis marker without looking at the context.

**oxfmt behavior**: the written text parses back to the same markdown and never contains `*/`.

- A text node is written as it appears in the source (escapes and character references kept)
- Emphasis is written `_x_` unless inside a word (`a*b*c` keeps `*`), strong `**x**` unless followed by `/` (keeps `__`)
- Descriptions written out without the markdown pass (one-line tag descriptions) get the same marker normalization in place

A bare URL with `__` (`http://x.io/__init__.py`) is strong per CommonMark, so it is still written `**init**` as upstream;
code spans, `<...>` autolinks, links and `{@link}` keep the URL.
Pinned by `descriptions/045-markdown-round-trip`.

## 14. Wrapping moves an `@word` to a line start, turning prose into a block tag

**Severity**: Medium — `--write` then `--check` fails, and the sentence is split into a new tag

```js
// Input
/** Pass the value through the options bag as described in the docs for the big @foo plugin here. */

// Upstream 1st pass
/**
 * Pass the value through the options bag as described in the docs for the big
 * @foo plugin here.
 */

// Upstream 2nd pass
/**
 * Pass the value through the options bag as described in the docs for the big
 *
 * @foo plugin here.
 */
```

**Root cause**: same as #12, `breakDescriptionToLines` ignores what a line start means to the next parse.
comment-parser starts a tag at a line-start `@` (`/^@[^\s/]+(?=\s|$)/`).

**oxfmt behavior**: `wrap_paragraph` never breaks before a word that starts a tag (same guard as #12),
decided by `oxc_jsdoc::parser::starts_block_tag`.
A tag name with `/` (an npm scope like `@scope/pkg`) is not a tag for comment-parser nor `oxc_jsdoc`,
so it may wrap to a line start as upstream does (oxc-project/oxc#28808).

Unlike comment-parser, the tag name ends at `{`:
upstream reads `@param{import('./a').B} x` as prose and joins it into the description,
so TypeScript loses the tag; oxfmt keeps it a tag.
Pinned by `descriptions/047-at-word-never-wraps-to-line-start`.

## 15. A multi-line `[name=default]` drops the name and the description

**Severity**: High, the parameter name and its description are lost

```js
// Input
/**
 * @param {string[]} [list=[
 *   "a",
 *   "b",
 * ]] The list.
 */

// Upstream
/** @param {string[]} */
```

**Root cause**: comment-parser reads a tag name within its line,
so `[list=[` is `spec:name:unpaired-brackets` and the tag keeps no name and no description.

**oxfmt behavior**: the `*` prefixes are stripped and the lines are kept as written.
Pinned by `main/031-multiline-default-value`.

## 16. A list item's first line ignores the marker width, exceeding printWidth

**Severity**: Low, the first line exceeds printWidth by up to the marker's width

```js
// Input, with printWidth: 120
/**
 * - Reads the manifest of every component the system lists, resolves each binding it declares against the components the system holds.
 */

// Upstream (the first line is 121 columns)
/**
 * - Reads the manifest of every component the system lists, resolves each binding it declares against the components the
 *   system holds.
 */
```

**Root cause**: `breakDescriptionToLines` adds the item's indent (`beginningSpace`) to the continuation lines before measuring them,
but measures the first line without it.

**oxfmt behavior**: the first line is measured with the marker and the outer indent, like the lines after it.
Pinned by `descriptions/048-list-marker-width`.

## 17. The info string of a code fence is cut to the language

**Severity**: High, text is lost

````js
// Input
/**
 * ```js title="a.js" {1,3}
 * a();
 * ```
 */

// Upstream
/**
 * ```js
 * a();
 * ```
 */
````

A longer fence is cut to three backticks too, so a fence in its code closes it.

**Root cause**: `descriptionFormatter.ts` writes ```` ``` ```` and `mdAst.lang`, and ignores `mdAst.meta`.

**oxfmt behavior**: the info string is kept as written, and the fence is longer than any in the code.
Pinned by `descriptions/049-code-fence-as-written`.

## 18. Wrapping moves a code fence to a line start, turning prose into a code block

**Severity**: High, the rest of the paragraph is lost on the second pass (with #17)

```js
// Upstream 1st pass
/**
 * The model replays the very last tool result message back to the user as one
 * ```json fenced block, so the reply appears.
 */

// Upstream 2nd pass
/** The model replays the very last tool result message back to the user as one */
```

**Root cause**: same as #12.

**oxfmt behavior**: `wrap_paragraph` never breaks before a word starting with ```` ``` ```` or `~~~` (same guard as #12).
Pinned by `descriptions/050-code-fence-never-wraps-to-line-start`.
