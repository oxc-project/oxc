# Formatter policy

Shared policy for every formatter crate whose `AGENTS.md` links here, built on `oxc_formatter_core` and integrated by `apps/oxfmt`.

Each crate's `AGENTS.md` holds only language-specific rules and the crate-local translation of these policies.
A single item's contract stays in its rustdoc and a version in its pin: point to them, never restate them.
A conflict between the two is a bug in one of them: until it is fixed, the crate file governs that crate, and the crate file lists the conflict in its "Known issues" (see "Fixing").

## Fixing

- Fix the cause, never stack patches: a special case added only to make one failing input pass (a context check, a flag, a magic number) is a patch
  - A root fix removes the patches it makes redundant
- Look for the bug's relatives (sites with the same check, assumption, or root cause) and fix them in the same change, or report the ones out of scope
- Fix in the layer that owns the cause (parser, core, another crate), never compensate downstream
  - The parsers are ours to keep the formatters small and fast: a parser bug is fixed in the parser, even when the fix waits for a release
- A crate's AGENTS.md "Known issues" lists what is meant to be fixed but deferred: MUST violations ("Comment placement"), conflicts with this policy, and layout problems
  - Not a low-priority comment placement ("Comment placement": neither ours nor Prettier's), fixed when its site is touched or it is reported

## Prettier compatibility

The goal is CONSISTENT, PREDICTABLE, EXPLAINABLE behavior; Prettier is the baseline we respect, not a target to match:

- Every output is explained by a rule of ours, by Prettier's output, or by an admitted divergence (see "Known divergences")
  - Where a rule of ours applies, it decides; a difference from Prettier is a divergence, recorded (see "Known divergences")
  - Where none applies, Prettier's output decides: a mismatch no admission reason covers is fixed to match it
- Conformance is a measure, not a target: a deliberate divergence lowers it and is still correct
- Prettier means its OUTPUT at the pin, the version in `apps/oxfmt/package.json`: the bundle, `apps/oxfmt`'s conformance and fixture verification all use it
  - Its source code is an analysis aid, never a porting target: pin behavior with fixtures, do not mirror its logic
- Prettier `main` and its issues are evidence, not the baseline: they show whether the pin's output is Prettier's intent, a known bug, or a bug already fixed there
  - Before fixing or admitting a mismatch, check them along with the `DIVERGENCES.md` entries and open oxc issues
  - Most of all before diverging: a fix there may already be the shape to take, or an upstream discussion may argue against it
  - Following a `main` fix is a judgment call: follow clear bug fixes, stay on the pin for unstable changes or ones the community pushes back on
  - A followed fix is a divergence from the pin, entered under (1)-(3) citing the PR

### Known divergences

Admission reasons (1)-(4) are checked in order: the first that applies is the `Why`, the other applicable reasons go in the prose.
(5) is outside that order: a temporary hold, only when none of (1)-(4) applies.
Every reason is OUR decision factor; Prettier's mechanism (comment attachment, `lineSuffix`, token lexing, ...) is explanation for the prose, never a reason.

- (1) `semantics`: Prettier's output would change program semantics (fails to re-parse, or re-parses to a different value/structure)
  - Verify semantics claims with the reference compiler/parser (tsc, dart-sass, lessc, ...), not intuition
- (2) `invariant`: Prettier's output breaks one of our formatter contract invariants; that set is closed, extending it is a policy change
  - Lossless: "Comment placement" below; losing a comment outranks moving one
    (whatever the compiler makes of it: a comment may carry tool meaning, `/*! */`, `-disable`, etc)
  - Comment meaning: the output changes a comment's next-node or next-line binding ("Comment placement" below); a changed parse or cast binding is (1)
  - Idempotency: a second pass must reproduce the first, layout included; a formatter with no fixpoint has no defined output
  - A comment moving with its meaning intact is not (2): ours keeping its position is (3) `uniform-rule (comment position kept)`;
    when the comment stays and the tokens around it change layout, that is (3) `uniform-rule (comment presence never changes layout)`
  - The `Why` takes no parenthetical except upstream issues; the prose names the broken invariant in one sentence (loses or alters a comment, loses a suppression, next-node or `-next-line` target, is not a fixpoint)
- (3) `uniform-rule`: our output follows a rule we apply uniformly; Prettier's output is admissible, we chose otherwise
  - The only judgment call among (1)-(3); the `Why` names the rule
  - The usual trigger is Prettier's internal inconsistency, one construct printed differently by context:
    - `uniform-rule (same construct, same output: <sibling>)`, we print the sibling's shape everywhere
    - The sibling is a construct Prettier ITSELF prints that way (measured), never a shape of our own; an entry that cannot name it is not admitted under this rule
      - Measure it with a source layout unlike the claimed output (e.g. off its print indent): Prettier printing a raw slice as written looks like the claimed rule otherwise
  - The rarer trigger is Prettier being consistent but sidestepping one of our rules (a user option governs everywhere, the `line_suffix` width rule, ...):
    - `uniform-rule (<rule>)`, and the entry body cites where the rule already applies (a section of this document, another crate, another construct)
    - A rule with no other application is not uniform; it needs a second application first
  - When both a named rule and a sibling apply, the `Why` names the rule: it holds regardless of what Prettier prints for the sibling
- (4) `cost`: The impact does not justify the matching cost
  - Admissible only when the difference is layout-only and rarely triggered; the entry states what matching would require
  - The usual cost is structural (our IR, printer or AST differs from Prettier's): the entry names the difference, which is its natural `Drop when`
- (5) `style-hold`: Prettier changed an intended style and we deliberately stay on the PREVIOUS Prettier version's output, pending an adoption decision
  - The `Why` cites the tracking issue that records the decision: `style-hold (oxc#NNNN)`; never a novel style of our own
  - Resolve by following the new style or re-classifying
  - An open upstream style debate (`status:needs discussion`) is not a hold: the pin's output is still matched

Rules:

- Every divergence has an entry in the owning layer's `DIVERGENCES.md` and a pin fixture
  - The owning layer decides the behavior: a language crate for single-language behavior, `apps/oxfmt` for embedding
    - A behavior core decides for every language (see "Text width") is a rule in this document;
      each language crate where it shows has its own entry and pin fixture, citing that section
  - The pin fixture is minimal and lives in the owning layer, distilled from whatever exposed the divergence; a file of an external suite (`conformance/externals/`) is never the pin fixture, it stays a regression net
  - The entry's `Pin:` names the fixture, which needs no link back; the why and the deviating lines live in the entry
- Refer to an entry as `DIVERGENCES.md#<slug>`, never by a quoted or bare slug or an upstream issue alone
- Entry format, with OUR behavior as the spec (the slug, `Why:` keyword, `Pin:` path and every reference are checked by `oxc_formatter_core`'s `tests/divergences.rs`)
  - `Why:` the reason keyword, its parenthetical, then upstream issues as bare references: `uniform-rule (same construct, same output: X; prettier/prettier#NNNN)`
  - `Conformance:` optional; the files failing `apps/oxfmt`'s conformance on the entry, one per sub-item (a note may follow it), as `externals/` paths under `apps/oxfmt/conformance/`; a path ending in `*` covers every path it starts with (e.g. a group of snippets)
  - `Drop when:` optional; only for a condition more specific than the pin-bump default
  - Body: an input/ours/prettier code example
  - No status, dates, or authors: listed = accepted, condition met = delete (git holds history)
- Lifecycle
  - A new conformance failure is acceptable only under this policy; it stays counted as a failure
  - A failing file no entry lists is unclassified
    - `oxc_formatter` (JS/TS) predates the entries: many of its divergences are not recorded yet, and recording one changes no behavior
  - At a pin bump (`apps/oxfmt/package.json`, then `download-externals`), re-run conformance: an entry no longer observed is deleted, the rest are re-checked against their reason
    - Only `Conformance:` paths are compared (stale-checked), an entry with only a pin is re-checked against Prettier by hand
- A documented divergence is never "fixed" by following Prettier
- `DIVERGENCES.md` holds entries only, opening with one back-reference to this section; `AGENTS.md` keeps policy translations and mechanism prose

## Comment placement

Comments are the user's: what they mean to machines is a MUST, the line breaks around them are kept by rule, their side of each token is best effort.

MUST (a violation is a bug even where Prettier disagrees: fixed once found, or listed in "Known issues" while deferred, see "Fixing"):

- Lossless and idempotent (reason (2)): every comment printed exactly once, its text as written, never added, dropped, or merged into another, the same on a second pass
- A comment keeps what a compiler or a tool binds it to:
  - Semantics: neither moving a comment nor keeping its place changes the code's meaning (e.g. a JS cast `/** @type {T} */ (x)` binds to the parens after it; a break after `return` changes what it returns)
  - The next node: a suppression comment, `/*#__PURE__*/`, `istanbul ignore next`, ...
  - The next line: the code that started the line after an own-line comment still starts it, nothing is glued after the comment on its line (`eslint-disable-next-line`, `@ts-expect-error`, ...);
    moving the comment to the end of the previous line keeps that, and so does an operator an option moves to the line start (`experimentalOperatorPosition: "start"`);
    a line starting inside a unit binds nothing (the unit rule below).
    A reader takes such a comment to be about that line too, so the check is strict: `.b` moved into `a.b` fails it although a tool would still match
  - Best effort instead: a directive bound to its own line (`-line`, `NOLINT`, ...; a `-next-line` variant covers it),
    and any binding this list does not name (range directives, file pragmas, ...) unless a crate's AGENTS.md names it
- A suppression comment (`prettier-ignore` / `oxfmt-ignore`) targets what follows it, which prints as written
  - A trailing one (after content on its line, the opener rule below aside) is an ordinary comment, even where Prettier honors it
  - JS/TS is the one exception: a trailing one also targets the node it trails (`oxc_formatter`'s AGENTS.md "Suppression")

Terms, by the comment's source line: own-line, only whitespace precedes it; ending its line, only whitespace then a line break follows it; alone on its line, both.

The line breaks around a comment are kept as written (`uniform-rule (comment line breaks kept)` where Prettier differs):

- A comment ending its line keeps the break after it; one alone on its line keeps the break before it too
  - The break after is what keeps the next-line MUST once an own-line comment moves to the end of the previous line, and what makes that move idempotent
- Only these drop a break, a closed list; a site dropping one otherwise is a low-priority bug (see "Fixing" for "Known issues"):
  - E1, closers, terminators and separators: a comment right before one trails the content before it (`1px /* c */;`, `calc(a /* c */)`, `a /* c */, b`; the token rules below)
  - E2, the opener rule (below)
  - E3, the unit rule (below)
  - E4, a break the language forbids or that would change the code's meaning (JS's `return` + break)
  - E5, an own-line comment with content after it on its line belongs to that content's line: the break before it is the layout's (e.g. CSS's value fill, where keeping it would not be idempotent)

Best effort, the comment's side of each token: it stays on its source side of every token.

- A site keeps it where it can do so predictably, never at a MUST's expense
- Every placement is one of two, which keeps it explainable:
  - Ours, placed by the rules here (the side kept, the line breaks, or the separator, opener and unit rules): a difference from Prettier is a divergence under (3),
    `uniform-rule (comment position kept)`, or the rule's name (`uniform-rule (comment line breaks kept)`, `uniform-rule (opener rule)`, `uniform-rule (unit rule)`)
  - Prettier's: a site not keeping the side prints what Prettier prints, which is neither a violation nor an issue;
    where Prettier's placement breaks a MUST, the site places it otherwise, a divergence under (1) or (2)
- A site keeping more than this (a comment's side, or a break E1 would let go) is never changed to Prettier's, recorded or not (many JS sites are not): record it instead
- A placement that is neither is a bug of low priority, unless it also breaks a MUST (see "Fixing" for "Known issues")
- How a site places a comment, relative to the tokens around it:
  - Line comments print via `line_suffix`
  - The formatter owns terminators (e.g. a statement's `;`) and the trivia up to them
  - The user owns content
  - Terminator vs separator: a terminator cannot be replaced by another token (`;` after a JS statement); a separator can (`,` / `;` between TS interface members)
    - Comments may move behind a terminator (per-language compat tables decide when); they always stay before a separator
      - Except a same-line line comment: it rides a `line_suffix` and lands just past the separator (`a // c\n, b` -> `a, // c`), the separator cannot follow it on the line;
      - an own-line comment leads what follows the separator instead
  - A grammar-fixed DELIMITER (braces, a head's parens, an argument list's parens) is neither: it bounds a region and stays user content
  - (JS/TS) Redundant expression parentheses are NOT delimiters: the formatter drops them and re-derives parens by its own rules, so any paren in the output is formatter-owned
    - Trailing comment inside the dropped pair moves behind the terminator, even across a re-printed pair
    - The source pair stays user content only where a sub-printer claims it and prints the comment inside (per-language tables)
    - Never across a re-printed paren that ends up on its own line (the same-line comment keeps its line)
  - The opener rule, Prettier's stance since prettier/prettier#1267:
    - A same-line comment right after an opening delimiter (`{ // c`, `( # c`, `[ // c`) is the body's first leading comment and moves to its own line;
    - A `-line` directive there loses its target (`-next-line` variants do not)
    - Applies to every opener uniformly; where Prettier's attachment does something else for a particular opener, that is an artifact to pin as a divergence, not a table to extend
  - The unit rule: a kind of construct read as one value and never broken inside, whatever its instance (e.g. a GraphQL type `[String!]!`; not `as const`, an `as` cast that happens to have a one-word type)
    prints a comment inside it after the whole unit, as the language prints a comment trailing the unit
    (GraphQL: a same-line one on that line, an own-line one on its own; CSS: on the line, before the `;`)
    - Each crate's AGENTS.md lists its units; a construct is not a unit unless listed there
    - No tool binds a comment to a line starting mid-unit (tools report at a node's start), so the move keeps every MUST
- Compat tables record measured Prettier behavior that is not derivable from principle: extend them by measuring Prettier, never by analogy, and pin every entry in a fixture

Per-language translations (which tokens are terminators, the compat tables, cursor bounds disciplines) live in each crate's AGENTS.md.

## Text width

Printed text is measured by its display width (`TextWidth` / `text_width`, via `unicode-width`):

- East Asian wide and fullwidth characters, and emoji presentation sequences count as 2
- Zero-width characters count as 0: nonspacing and enclosing marks (`Mn` / `Me`), and format characters (`U+200B..U+200F`, `U+FEFF`, ...)
- A tab counts as `tabWidth` wherever it sits, not up to the next tab stop (Prettier counts it as 0, prettier/prettier#20381)
- Everything else counts as 1, ambiguous width included
- A text holding a line break measures up to it, as Prettier measures a `literalline`;
  Prettier measures a plain string holding one by its lines' widths summed (each language crate's entry where it shows)

This holds for the printer's line width and for every heuristic comparing text with a column budget (`tabWidth`, a share of `printWidth`, a short object key, ...),
never a byte or UTF-16 length, even where Prettier uses a JS `.length`.

## Blank lines

An empty line takes no indention: a container's prefixes print up to the last visible one, trimmed (a blockquote's `>`).
A whitespace-only line of verbatim content is content, and keeps its whitespace.

- The printer writes an empty line's indention only when content claims it, whatever line break ends the line:
  a hard line, a literal line, or a newline inside a multi-line `Text` (`oxc_formatter_core`'s AGENTS.md "The printer never trims")
- Prettier trims at its hard lines only: after a literal line (a verbatim block, an embedded part's strings in a container)
  it writes the indention on a blank line (each language crate's entry where it shows)

## Shrinking the IR

A perf change may write adjacent pieces as one text (a source slice), or drop a group / fill that decides nothing, when the output stays byte-identical.
The printer cannot tell:

- Widths add up across a boundary with an ASCII character other than a keycap base (`#`, `*`, a digit) on either side ([Text width](#text-width))
- `fits_text` measures a multiline text up to its first line break and `print_text` tracks the column through it, joined or not
- A group around a single group decides as its content does (its id still has to exist where a condition reads it); so does a fill of one entry, with no separator to decide

A group with no line break inside still decides something:
its start, printed in break mode, measures the rest of the line and clears a pending re-measure (`measured_group_fits`, Prettier's `shouldRemeasure`),
which a line break or a multiline text printed in flat mode leaves behind.
Without it, the next flat group measures instead and can break where it printed flat, so `oxc_formatter`'s `tests/fixtures/js/jsx/issue-27496.jsx` changes when such groups are dropped.

What walks the texts after formatting (every `map_text_in_ir` caller, and placeholder substitution) sees each text alone,
or with the next text of its slice when only tags lie between (`NextText`, for a `${` to escape),
so a joined boundary must not form what it looks for, and a split one must not split it beyond that (across a line or interned content, a placeholder's sentinel at all).

## Error semantics

`format()` / `format_to_ir()` return `Err` whenever they cannot produce output they can stand behind:

- Any parse error bails out, even from an error-tolerant parser: never format a broken AST
- Print-stage internal errors are also `Err`
- The caller (oxfmt) decides what happens next

A parse error is a SAFE failure (the input is left as-is); silent token corruption is the UNSAFE one.
When triaging a report: don't corrupt → then accept → then pretty-print.

A part in another language (or the host's own, Astro's frontmatter) fails alone, printed as written, where its boundary does not depend on it, and the rest formats:

- Its boundary is found without its grammar: by delimiters (a fence, a tag, a quote, `}}`) or by tokens only (strings, comments, bracket depth)
- The language's reader finds the same boundary (a parser's oracle)
- It prints byte for byte as written

Every language fails at the smallest such region: a JS file's statements are bounded by its grammar (ASI, brackets), so its region is the file,
and a part embedded in it (CSS-in-JS, a Markdown fence, an HTML `<script>` body, Vue's `{{ }}`) is its own.
A language accepting more (CSS's error recovery, JSON's comments) is what its reader accepts, not a recovery: a broken part is never laid out.

## Verification

Whenever comparing output against Prettier (fixture verification, manual checks), use the oxfmt-bundled one:

```sh
# A bare `npx prettier` is NOT installed at the repo root; the bundled one is the pin's version
node apps/oxfmt/node_modules/prettier/bin/prettier.cjs --parser <parser> --print-width=100 <file>
```

NOTE: Prettier's default `printWidth` is `80`, but Oxfmt is `100`.

Fixture tests, `conformance:fixture` and `conformance:prettier` re-format every output and record idempotency violations in their snapshots/reports.
Fixture tests and `conformance:fixture` also format the input's CRLF / CR / BOM variants and record any that formats differently;
a crate excludes a variant its language or entry point does not read as the same text (`FixtureFormatter::input_variants`, e.g. TOML has no lone CR line break).
Fixture tests also assert the lossless contract through `FixtureFormatter::fingerprint` (`oxc_formatter_tests`): a loss fails the test instead of being pinned.

### Fixture tests

Snapshot tests driven by fixture files under `tests/fixtures/`, on the shared harness (`oxc_formatter_tests`, see its module docs);
they cover what the Prettier conformance suite does not (suppression, divergence pins, embedded shapes, ...).
A language crate's fixtures cover only its own side (e.g. `format_to_ir` on a fragment): they run without a dispatcher, so an embedded body stays verbatim.
`apps/oxfmt`'s own fixtures (embedding / dispatch / oxfmt-only options) live in `conformance/fixtures/`, see `apps/oxfmt`'s `AGENTS.md`.

```sh
cargo test -p <crate>
# Review / accept snapshots after intentional changes
cargo insta test --accept -p <crate>
```

Every expected output must be verified against Prettier at the pin, every row of the snapshot (the harness adds `printWidth` 80 and 100);
in a pin fixture, every line except the ones its entry shows as deviating.

### Prettier conformance (`apps/oxfmt`)

Every formatter is checked through Oxfmt, so embedded parts are formatted as users get them; failures are tracked, not passes.
`conformance:prettier` runs Prettier's own suite and reports per language in `conformance/snapshots/prettier.snap.md`; `conformance:live` runs real-world projects and the plugins' suites on the spot, see `apps/oxfmt`'s `AGENTS.md`.
Requires a dev build first.

```sh
pnpm --dir apps/oxfmt build-dev
# Prettier's suite only, `download-externals` with no name fetches every source `conformance:live` needs too
pnpm --dir apps/oxfmt download-externals prettier
pnpm --dir apps/oxfmt conformance:prettier
# Debug Prettier's suite for a path
pnpm --dir apps/oxfmt conformance:prettier --filter <path>
```

The suite is downloaded to `apps/oxfmt/conformance/externals/prettier/`, at the pin.
It is gitignored, so use `rg --no-ignore` (or `-u`) when searching it.
