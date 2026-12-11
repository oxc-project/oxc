# Coding agent guides for `crates/oxc_formatter_css`

Follow @../oxc_formatter_core/FORMATTER_POLICY.md , this file holds only the CSS/SCSS/Less-specific rules and translations.
Known divergences live in DIVERGENCES.md.

## Overview

Prettier compatible CSS/SCSS/Less formatter (`oxfmt`'s Tier 1 backend), using the `oxc_formatter_core` APIs.

### Forked parser

Parses with [`oxc-css-parser`](https://crates.io/crates/oxc-css-parser), a `raffia` fork pinned via the workspace `Cargo.toml`.

The fork adds:

- `template_placeholder` option: backtick-delimited `` `<prefix><digits>` `` markers tokenized as one typed `Token::Placeholder`
  - the css-in-js parse mode, enabled only by `format_to_ir`
  - Rationale, gating and per-position coverage: see "css-in-js specifics" below
- Bug fixes toward the reference compilers for valid CSS/SCSS/Less syntax `raffia` miss parses or rejects;
- The acceptance line: see "Acceptance" below

Prettier operates on `postcss` + three sub-parsers (`postcss-selector-parser`, `postcss-values-parser`, `postcss-media-query-parser`) and depends on `raws` (source gaps).

`oxc-css-parser` parses everything structurally in one pass; source gaps are recovered by comparing span boundaries (`hasEmptyRawBefore(x)` == "no gap between spans").

### Error semantics

The shared policy applies; CSS specifics:

- `oxc-css-parser` is error-tolerant via `parser.recoverable_errors()`, but any parse error still bails out
- `TopLevelDeclaration`: a root declaration in Css and Scss, so standalone `format()` rejects it (oxc-css-parser AGENTS.md "Acceptance")
  - `format_to_ir()` parses a fragment (`CssRoot::Fragment`, the parser's `block_contents`): the root follows the rules inside a block, so it is a statement
    - `` css`display: flex;` `` is the dominant css-in-js shape, and MDN-style property snippets in Markdown code blocks
  - Less parses and formats it: less.js accepts it at parse time and fails only at eval

### Comments

`oxc-css-parser` does not attach comments to the AST;
they are collected via `ParserBuilder::comments()` into a positional cursor over `CssComment { span, inline }` (`inline` = `//`).

Ownership is a claim discipline, not attachment: each printer claims the comments inside what it prints, in source order.

- Statement level: `write_comments` before the statement (then `write_statement_separator`), `write_terminator_tail_comments` before its `;`
- Value level: a comma group claims its own head (`write_comma_group`); a bare value has no group to do so,
  its CALLER claims (`write_list_element` / `write_top_level_list_element`), never `write_component_value` itself (a `//` hardline would land inside the indent an arm opens)
- A printer writing a source slice as its text (a glued `and(...)`, `layer(...)`) claims the comments in it, or they print again after it;
  one writing a closing `)` / `]` claims the comments before it (`flush_trailing_value_comments` up to it), or they cross it.
  A node's span may stop at its last child, not its `)`: bound the claim by the delimiter, not the child
- After each statement, the sequence DISCARDS unclaimed comments inside the statement span:
  a monotonicity guard (the cursor must never point before a printed position), not a placement rule.
  A comment reaching it is LOST (the lossless contract), so every new value position must claim its leads
  - Debug builds assert it (`unclaimed comment dropped`), and that `write_comments_before_block` gets none from inside the prelude

The value-level claim helpers (`print/value.rs`), by where the comments sit:

| Helper                                                                | Writes                                                                | For the comments                                                                         |
| --------------------------------------------------------------------- | --------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `flush_value_comments(upper)`                                         | each comment, a space after it                                        | leading an element                                                                       |
| `flush_trailing_value_comments(upper)`                                | a space, then each comment, glued to what follows                     | before a closer, separator or terminator                                                 |
| `flush_paren_tail_comments(r_paren, body_hard_broken, after_content)` | the comments before a `)` / `]`, an own-line `//` keeping its line    | ending a paren group; `after_content: false` when they are its whole body (`f(/* c */)`) |
| `write_colon(colon_start)`                                            | the comments before a `:`, then the `:`                               | before the `:` after a name or a key                                                     |
| `write_text_with_leading_comments(span)`                              | the leads, then the token's source text                               | leading a raw token (an operator, a parameter name)                                      |
| `write_verbatim(span)`                                                | a source slice, claiming the comments inside it (`claim_comments_in`) | inside a raw region                                                                      |

#### Comment placement

The shared rules (FORMATTER_POLICY.md "Comment placement") apply; this section records their CSS translation:

- Units (the policy's unit rule): `!important`, whose inner comments `write_important_annotation` prints after it, as trailing ones (` /* c */` before the `;`)

- Comment gaps: the gaps around a block comment inside a value or a prelude are the formatter's, as the gaps between tokens are,
  while the comment shares its line with both neighbors (the line rules below hold otherwise).
  The comment sits like an element of the value, whatever its source gaps (DIVERGENCES.md#comment-gaps):
  - The tokens that hug an element hug it:
    a prefix token before it (`(`, `[`, `#{`, a unary operator, Less `~`): `f(/* c */ 1)`, `-/* c */ $x`;
    a closer, separator or terminator after it (`)`, `]`, `,`, `;`, the `:` after a name or a key): `f(1 /* c */)`, `k /* c */: v`
  - One space between it and anything else: `a + /* c */ b`, `1px /* c */ solid`, `and /* c */ (`
  - A gap a compiler reads stays as the compiler needs it. dart-sass (before a number) and less.js read a `+` / `-` after whitespace,
    glued to what follows, as a sign, and otherwise as an operator, a comment counting as no whitespace:
    - an operator glued after a comment takes a space after it too (`1/* c */-2` -> `1 /* c */ - 2`, never the sign `1 /* c */ -2`),
      in values and `@if` conditions (`is_sign_glued_after_comment`);
      in `calc()`, where `+` / `-` keep their source glue, it stays glued to the comment (`calc(1px /* c */+@a)`)
    - a Less keyword `-` keeps its glue to a comment after it (`1 -/* c */ 2` is no operation, `1 - /* c */ 2` is `-1`)
  - Raw regions ("Printing raw vs typed") keep their bytes, comments included: selectors, an unquoted `url()`'s contents, Less mixin arguments and guards
  - A raw `-` token (a CSS value the typed grammar could not read) is no prefix token: it may be an operator as well as a sign,
    so a comment beside it takes its spaces (`- /* a */ url(x)`)
  - Not the comments inside `!important` (the unit rule above)
  - The `:` after a name or a key (a variable, a parameter, a map key, a keyword argument) is a separator for FORMATTER_POLICY.md's E1 (`write_colon`):
    a comment before it trails the name, joining its line (`$x /* c */\n: v` -> `$x /* c */: v`);
    a declaration keeps such a line break as written (DIVERGENCES.md#declaration-colon-comments)

- `,` is a list SEPARATOR: a comment between an element and its comma stays BEFORE the comma
  - `a /* c */, b`; comments after it lead the next element, except a `//` on the comma's line (line rules below)
  - Declaration value lists (`write_value_groups`) and function arguments (`write_function`) route every comma through `write_group_comma` with the comma offset paired to its group
  - `split_comma_groups` returns `(group, Option<comma_start>)`; SCSS/Less lists pair `comma_spans`
  - A new comma site must take the pair, the shape makes taking the groups without the commas a visible choice, not an accident
  - Adopted by every comma writer (function/include args, maps, paren/sass lists, `@mixin` params, `@each` bindings, keyframe selectors)
- `;` is a declaration TERMINATOR, and unlike JS (`oxc_formatter` prints `1; /* c */`) a block comment before it stays before it:
  - `value /* c */;`, uniformly for declarations, `$var` / `@var` values and `!flag`s (`write_terminator_tail_comments`)
  - A tool binding, which makes it a MUST (FORMATTER_POLICY.md "Comment placement"):
    postcss keeps such a comment in the value's raw text, and plugins read it there,
    e.g. RTLCSS value directives (`padding: 1px 2px /*rtl:2px 1px*/;`); moved behind the `;`, it no longer changes the generated stylesheet
    - Settled: aligning with JS was tried and dropped for this, do not reopen it without a new argument about tool bindings
    - Nor is it JS's situation: JS's `;` is optional anywhere (ASI, so `semi: false` can drop it),
      while CSS's grammar requires a `;` between declarations (only one before `}` may go), so it is never the formatter's to drop
  - A `//` before the `;` rides past it (`value; // c`), as the `;` cannot follow it on its line; the comments after that `//` come along.
    It is gone after compiling, so no tool binds it
  - The gap before the `;` is the formatter's and is dropped (`/* c */ ;` -> `/* c */;`), see DIVERGENCES.md#terminator-gap-normalized
- The positional cursor makes ownership a bounds discipline, not an attachment one:
  - a flush's upper bound must never extend past the next piece of user content,
  - and a declaration's `tail_bound` may only be consumed by the LAST comma group (`write_value_groups` clears it for every other group)
- Line rules in CSS terms: `//` comments force a hardline after;
  - a `//` on a list `,`'s line stays there (`1, // c`, like JS), together with the block comments glued before it on that line;
    Prettier's CSS moves it below as the next element's leading comment (DIVERGENCES.md#line-comment-after-comma)
  - a `//` before a list `,` rides past it (`a // c\n, b` -> `a, // c`), an own-line comment there leads the next element;
    a `//` glued to a prelude's end stays there and `{` starts the next line (DIVERGENCES.md#line-comment-before-block)
  - the comments before a structured prelude lead it through one flush (`write_leading_comments`; a `//` breaks, the prelude continues one level in),
    as do a Less `@import`'s after its `(options)`, except `@import`'s, which its path fill places itself (a comment fuses with the path after it)
  - inside it, the prelude printer places its own comments, word by word (`value::write_with_comments`: own-line ones lead the word, glued ones trail it),
    and `write_at_rule` writes whatever is still pending before the `;` / `{`, so a prelude comment is never lost
  - own-line comments stay own-line at statement and trailing level; a value-level BLOCK comment is a fill item (joins the line when it fits), own-line or not:
    - freezing an own-line one would pin a wrapped layout (= not idempotent)
    - its source line breaks still hold where content follows (`BlockCommentAfter::Space`, DIVERGENCES.md#block-comment-ending-line):
      the break after one ending its line, and the break before one alone on its line too;
      the output keeps both, so a second pass agrees
    - a prelude word's glued comment ending its line keeps the break too (`write_with_comments`), unless `;`, `,` or a closer follows
  - a `style` attribute's statements share a line when they fit, and its comments take the same separator (`write_statement_separator`):
    they share the line exactly when the declarations do, own-line ones included (a same-line comment pair keeps its space)

### Line endings

`parse_stylesheet` normalizes `\r\n` and lone `\r` to `\n` BEFORE parsing.

Unlike other formatters that normalize locally where needed, CSS has too many verbatim slices to handle case by case.
And without this, raw `\r` reaching the core `text()` builder would panic.
Parse and print both use the normalized source, so spans stay consistent.

The configured `end_of_line` option still applies, the printer emits the chosen line ending when materializing multiline `Text` IR.

### css-in-js specifics

`format_to_ir()` accepts SCSS-like source with the host's markers in place of `${}` interpolations (`oxc_formatter`'s `CssInJsTemplate::PLACEHOLDER`, handed over as `CssEmbeddedIn::CssInJsTemplate`).
`oxc-css-parser` tokenizes each as a typed `Token::Placeholder` via the fork option `template_placeholder` (`format.rs` passes the inner affix; the backticks are the parser's, see "The fork adds").

Each parses into a typed node that the printer emits as a `FormatElement::EmbedPlaceholder(N)` marker (`print/mod.rs::write_placeholder`), plus a `Text` for any glued suffix; the JS host (`oxc_formatter/embed/css.rs`) substitutes `${exprN}` back. No output-side string protocol — the index is carried structurally.

Per-position layout, the non-obvious rules below;
the exact set of supported positions (incl. id / attribute-value / class selector) is whatever the `embedded/scss/*-placeholders.scss` fixtures exercise, not this list:

- Statement position: a `Statement::Placeholder` (`write_statement`) source-driven layout:
  - The `;` is kept only when the source has one; consecutive placeholders preserve the source whitespace (`${a} ${b}` on one line, `${a}\n${b}` on two)
  - A `;`-less placeholder opens a postcss "swallow" run: following declarations keep a source-driven `;` until a source `;` ends the run (`write_statement_sequence_bounded`)
  - `${foo}: ${bar}` parses as a declaration whose property NAME is a placeholder
  - Glued placeholders and static parts interpolate into one name like `#{}` (`${a}-${b}`, `x-${a}`); see DIVERGENCES.md#placeholder-property-name
- Value position: `ComponentValue::Placeholder`; rides existing gap-based separator rules
  - One added rule: glued to a paren group → `Separator::SoftBreak` (`${fn}(30px)` breaks BEFORE the parens)
- Selector position: `InterpolableIdent::Placeholder`; a placeholder mid-selector, outside a string or a comment, still triggers "garbage mode" in `write_selector_list`
  - Emits the raw source slice with whitespace runs outside strings and comments collapsed (sentinels split back out to `EmbedPlaceholder` via `write_text_with_placeholders`), never breaking
  - Mirrors `postcss-selector-parser` degrading on at-words
  - A statement-position placeholder-led selector must not absorb across a newline (oxc-css-parser `placeholder_starts_qualified_rule`): `${mixin}\n& > .x {}` is two statements
- String / `url()` / comment position: the CSS lexer keeps these opaque, so a sentinel inside them stays in a verbatim `Text` (no `EmbedPlaceholder`)
  - The JS host (`oxc_formatter`) counts these and substitutes them through its `Text`-sentinel branch, a deliberate string-scan fallback at the edges of the typed path
  - The expression prints the same as an `EmbedPlaceholder` one; inside a comment it may sit in a `line_suffix`

`tests/fixtures/embedded/scss/*-placeholders.scss` is the source of truth for which positions parse and how they print (the `embedded/` harness runs `format_to_ir` with the option on); add a fixture there when extending coverage.

### Front matter (yaml-in-css)

The envelope contract (host opt-in, detection, frame composition, refusal semantics) is core's (`write_front_matter` / `spec::front_matter`; boundary layer 5 in `oxc_formatter_core`'s AGENTS.md); this crate's side (the embeddable set, blank-and-compose wiring, the gap rule) lives in `format.rs`.
FM behavior is verified through oxfmt; this crate carries no dispatcher-wired FM tests.

## Prettier mapping

### Acceptance

What the parser takes in is oxc-css-parser AGENTS.md "Acceptance": one grammar owner per variant.
Never "postcss keeps the bytes", never "Prettier prints it".

The formatter's side: postcss gives Prettier statements whose selectors, values and params are strings, and Prettier re-tokenizes those with its own sub-parsers and word rules.
We have a typed grammar instead, so Prettier is the oracle for the layout of what both sides structure the same way;
where its string handling produces a shape our grammar does not (a re-spaced raw run, a re-split word), DIVERGENCES.md records the case and we do not follow.
Below a statement the typed grammar is the only structure; raw is an admission (a hole in our grammar, or bytes that ARE the value).

What the formatter relies on per shape:

- postcss property names: printed verbatim, lowercased
- raw-prelude rules (`x: { ... }`, numeric-led statements): `UnknownQualifiedRule`, the prelude prints verbatim
- root declarations: see "Error semantics"
- `.scss` / `.less` must compile; a shape only postcss-scss / postcss-less accepts is a report to close, not a gap
- Tailwind (`@tailwindcss/postcss`), postcss-simple-vars, nested-config dialects all sit inside the lines above

### Printing raw vs typed

- Raw is verbatim where the grammar owner says the bytes ARE the value:
  a raw name (with the usual lowercasing), a raw prelude, unknown at-rule params, and a custom property value the typed grammar could not read.
  A postcss-simple-vars value or a Less variable value the typed grammar could not read is verbatim too: the plugin / `@{name}` substitutes those bytes textually.
  "Raw plus a little normalization" is the failure mode: re-spacing unknown params corrupts Tailwind syntax (`dark:bg-x` → `dark: bg-x`, `py-1.5` → `py-10.5`).
  A normal property's `<any-value>` fallback is not raw in this sense; it rides the value writer
- The one sanctioned "raw plus normalization" (`adjust_numbers_and_strings`):
  Less mixin calls / params / guards, Less verbatim preludes, and a media keyword glued to its parens (`and(...)`, every variant)
  - It re-scans bytes, so every token it does not know is a corruption risk: only STANDALONE numbers normalize, and strings re-quote
  - Verbatim: comments, unquoted `url()`, hash tokens (`#1e0`, never `#1`), and glued number runs, head included (`a.10.2`, `1.20.3`)
  - Glued-run rule shared with the typed side (`is_word_glued_number` / `is_glued_number_head`); change both together
- The print-layer word heuristics (`value.rs`) rebuild postcss's word model from spec tokens.
  A new one is admitted when its scope is bounded and it improves how structured output is laid out;
  never to match a fixture, and never to reproduce Prettier's string handling

### Case

Lowercased: what the spec makes ASCII case-insensitive AND that can only be a keyword in its position.
e.g. at-rule names (not in SCSS: DIVERGENCES.md#scss-at-rule-name-case),
property names (a `@supports` declaration's included), media feature names, media types,
`only` / `and` / `not` / `or`.
Everything else prints as written:
values (a value may be a case-sensitive custom ident: `animation-name`, `grid-area`; keyword values are a linter's `value-keyword-case`),
case-sensitive names (`layer(FOO)`), identifiers carrying a variable or interpolation marker (`@PHONE`, `#{$Q}`),
and syntax whose meaning comes from a tool's string match rather than the spec (`/DEEP/`: vue-loader and Angular match `/deep/` literally).

A normalization that could change what a consumer reads is never applied, even from broken to working
(`and(max-width: 1px)` stays glued).

### Absorbing dialect tokens

Plugin dialects (`xstyled` dotted tokens, Tailwind `theme()` paths, postcss plugin at-rules, ...) are absorbed at the highest rung that covers them, cheapest first:

1. Unknown at-rule params verbatim: Tailwind, postcss-mixins, ICSS ride it for free
2. Raw fallbacks when the typed grammar rejects
3. A word heuristic, under the conditions above
4. A typed node, no flag, ONLY when the formatter must make layout decisions INSIDE the construct and Prettier formats it structurally (`PostcssSimpleVar`)
5. A dedicated `CssVariant` only for real languages with reference compilers. Never for a plugin

A report is first translated into "which line, which shape or which rung is this?", never "how do we support plugin Xxx?".
Triage follows the shared policy (don't corrupt → then accept → then pretty-print); the CSS-shaped UNSAFE failure is silent token corruption like `sandstone.10` → `sandstone 0.1`, or `#1e0` → `#1` / `a.10.2` → `a.100.2` in a raw slice.
Specific plugin names accumulating in code is the red flag.

### Tailwind `@apply` sorting (`CssFormatOptions::sort_tailwindcss`)

Ports prettier-plugin-tailwindcss's `transformCss`: `@apply` params become `FormatElement::TailwindClass(index)` elements
and a host-supplied `TailwindSorter` does the ordering and dedup outside this crate.

### postcss-simple-vars (Css only)

Covered: `$var: value !important;` declarations (root and inside rules), `$var` references in property values and at-rule preludes,
`$(var)` interpolation in property names.

NOT covered: `$(var)` interpolation inside values and selectors (`.icon.is-$(network)`, rejected: DIVERGENCES.md#grammar-owner-rejected), selector-position bare `$var` (`.$prefix`), comment substitutions (`<<$(var)>>`).

## Verification

### Fixture tests

The harness snapshots both `--print-width 80` and `100`; verify fixtures at both widths.

### Manual checks

```sh
cargo run -p oxc_formatter_css --example css_formatter file.css                  # defaults to --print-width 80
cargo run -p oxc_formatter_css --example parse_debug -- --syntax scss file.scss  # dump oxc-css-parser AST
cargo run -p oxc_formatter_css --example embedded_debug file.scss                # format_to_ir entry
```

`DUMP_IR=1` prints the `FormatElement` stream before printing.
