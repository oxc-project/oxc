# Coding agent guides for `crates/oxc_formatter`

Follow @../oxc_formatter_core/FORMATTER_POLICY.md , this file holds only the JS/TSX-specific rules and translations.
Known divergences live in DIVERGENCES.md.

## Overview

JS/TSX formatter (`oxfmt`'s Tier 1 backend), ported from [Biome](https://github.com/biomejs/biome)'s `biome_js_formatter`.
It turns a parsed AST into an IR ("Document") of `FormatElement`s, then prints that IR via the shared `oxc_formatter_core` Printer.

The AST glue under `ast_nodes/generated/` comes from `tasks/ast_tools` (`just ast`).

## JS/TSX formatter specific features

### Sort imports (`ir_transform/sort_imports/`)

- Inspired by `eslint-plugin-perfectionist`, but not fully compatible
- Implemented purely as a Rust IR transform; requires no `SessionServices`

### Format JSDoc (`formatter/jsdoc/`)

- Derived from `prettier-plugin-jsdoc`, but not fully compatible
- See `tests/jsdoc/fixtures` for the covered behavior
  - See also `tests/jsdoc/upstream-jsdoc-bugs.md`
- Implemented in Rust as a comment-text rewrite at print time (`formatter/trivia.rs`), not an IR transform
- Non-JS fenced code blocks of the `prettier-plugin-jsdoc` set go through the session's optional `StringEmbedder`;
  without it (or on failure), and for any other language, they stay verbatim
- Covered by plain fixture-pair tests (`--test jsdoc`, committed input/expected pairs);
  a mismatch is a failing test, not a tracked conformance-report entry

### Sort Tailwind CSS

- Backed by `prettier-plugin-tailwindcss`, but not fully compatible
- Classes are collected during IR construction and sorted in one batch when the IR is stringified
- Requires the session's `TailwindSorter` service (the sort itself is delegated to the host)
- Covered by Oxfmt's fixtures (`apps/oxfmt/conformance/fixtures/sort-tailwindcss/`), since only the host sorts
- Deliberately unlike the plugin, nothing in the arguments of a nested non-Tailwind call is sorted
  (tailwindlabs/prettier-plugin-tailwindcss#426): `cn(x.includes("a  b"))` keeps `"a  b"`, which the plugin rewrites
- Known limitation, left since the triggers are rare and a fix would thread Tailwind state through `SimpleArgument`:
  a multiline template collapsed by sorting is still judged by its source line breaks in some layouts,
  so a Tailwind call with one inside a member chain can take a second pass to settle
- Known limitation, left as the plugin does since nobody writes it and a fix would couple every layout check assuming collapsed classes:
  - classes are split on whitespace in the source text, so an escaped whitespace in a JS string or template (`\` + a space, or a line continuation) is torn apart, and the output can fail to re-parse (`"foo bar \⏎"` becomes `"foo bar \"`)

### Wrap class names (`utils/tailwindcss.rs`)

- Inspired by `prettier-plugin-classnames`, but its output is not a goal: the layout follows this formatter's own rules
  - wrapped lines always sit one indentation level deeper than the code the string sits in, the `indent` it is written in:
    in a ternary, one level past the branch's alignment (the plugin varies it by position: attributes, ternaries)
  - a string fits by the usual rules, what follows it on the line included (the plugin measures the string alone,
    and keeps a single class attribute on the tag line when only the closing `>` overflows)
  - boundary spaces are trimmed as sorting trims them; a template is never turned back into a quoted string
  - object keys are not wrapped, and a template literal with `${...}` wraps only inside the class runs between its expressions:
    the space between two expressions (`` `${a} ${b}` ``) is no break point;
    a class string inside `${}` wraps only when the `${}` is laid out across lines (its source holds a line break),
    as a template printed on one line keeps its `${}` flat (`remove_soft_lines` prints a wrapped class list unwrapped)
  - a configured function matches through member accesses (`cva.x(...)`, `tw.div`), not through a call:
    `clsx(a).join(" ")` takes no class list (sorting keeps prettier-plugin-tailwindcss's rule, which also matches it)
  - only ASCII whitespace separates classes and is trimmed at a string's edges, as the DOM's `classList` reads them
  - only strings in a class position wrap (`narrow_class_context`); the plugin also wraps a template in a comparison
    or in the argument of a nested non-class call, changing that value
  - with `syntaxTransformation`, an attribute string holding an HTML character reference (`&amp;`) keeps its quotes
    and wraps in place: JSX decodes the reference in an attribute string but not in a template
  - a wrapping class attribute with several classes never takes the single-string-attribute layout,
    so the layout is the same whether `syntaxTransformation` has turned it into `` {`...`} `` or not
  - `classNames` is not wrapped out of the box (the plugin always supports it); list it in `functions`
  - `endingPosition` and `classnamesPrintWidth` are not supported yet; a per-content line width would now cost
    only the wrapped class lists (`print_wrapped_class_list`), not every file
- A wrapped JSX attribute string carries the newline into the runtime `className`.
  Babel collapses it and SWC does not (verified), so a React Compiler build hydrates with a mismatch
  (facebook/react#35481, prettier-plugin-classnames#113); `syntaxTransformation` prints a template literal instead, which both keep
- Shares the class context with Tailwind sorting; a string targeted only by wrapping is registered with the session only where it wraps,
  as an unsorted class (`FormatSession::add_unsorted_class`), which never reaches the sorter
- A wrapped class list is one `FormatElement::TailwindClass { wrap: true, .. }`, which the printer prints as a `fill` of the (sorted) classes (`oxc_formatter_core`'s `print_wrapped_class_list`),
  so the IR needs no pass after sorting, and an embedded program (`format_to_ir`, e.g. a `jsx` code fence in Markdown or a Vue `<script>`) wraps like a file;
  requires no `SessionServices`, so it also works in the pure Rust build
  - a flag, not a variant of its own: every `FormatElement` variant slows the printer's hot `match`es,
    and two more (one per form) cost about 0.3% of the formatter's instructions with the option off
- Covered by `tests/fixtures/js/wrap-class-names/`, whose expected output matches the plugin's except where the points above apply

### Embedded language formatting

Two directions: xxx-in-js (e.g. CSS in template literals), where this crate is the host, and js-in-xxx (e.g. a Vue `<script>`, `{{ }}`), where it is the child.

#### xxx-in-js

xxx-in-js goes through the `FormatDispatcher` that Oxfmt assembles: a Rust formatter serves the language when one exists, otherwise Prettier's Doc is converted to IR as the fallback.

As the JS host, this crate also owns the parent-side concerns in `print/template/embed/`:

- template-literal escape on returned IR
- placeholder marker insertion / survival validation / `${expr}` substitution
- `.raw` vs `.cooked` selection

Language formatter crates stay free of these rules.
Where embedded languages are not formatted (`embeddedLanguageFormatting: off`, `FormatSession::formats_embedded_languages`), templates print verbatim.
Where they are, the layout around an embedded template (a sole argument, an arrow body) is decided from the AST (`embed_hug`), not from the source shape or whether its content formats.
See `embed/mod.rs` for the shared helpers and `embed/{css,html,graphql,markdown}.rs` for each site's wiring.

#### js-in-xxx

A host dispatches a part of its document (`format_to_ir`), its marker translated by the orchestrator into:

- `JsRoot`: what the code parses as, and how its kind prints
- `JsEmbeddedIn`: what the host does with it, whatever the kind

This formatter knows nothing about the host's vocabulary; it wraps the source to parse it as the root says.
It drives the context-dependent decisions: the layout in the host's delimiters, the quote style, the handler's semicolons.
The IR goes between the host's delimiters as is: the host names the layout (`ProgramLayout` / `ExpressionLayout`), and this builds it, hugging as the AST says.
Host text that goes inside that layout ends the dispatched text, its length a marker (`ExpressionRoot::host_suffix`: an Angular alias, ` as x`), and prints as written after the root:
the host never adds to the IR, which comes back alone.

What the host reads of the code is the contract: the output reads to the host as the input does, code it does not accept included.
The markers say how it reads (`JsEmbeddedIn`, `ExpressionRoot`'s flags, `ProgramSemicolons`):

- Where a print rule keeps the reading with what the formatter owns (a `;`, parens, a line break), it applies
- Where none does, or the output would read otherwise for the host (code it does not accept would be accepted), `format_to_ir` returns `Err`: the host prints the code as written

Known gaps, left as is for their cost (loud: the host fails to compile the output; silent: it reads otherwise unnoticed):

- `ExpressionRoot::ends_at_double_brace` keeps only an object from printing `}}` (`print/embedded/expression.rs`);
  a function or class body right before another `}` can still print it (`${() => {}}`, `{a() {}}` without bracket spacing).
  Which code prints a `}` last is every node kind ending in one, and whether a `}` follows is the printer's breaks;
  an object is the common case, and the one Prettier keeps. Loud
- A `;` the formatter adds or drops below the top level can decide whether the code holds one, which the host reads it by (Vue's `exp.content.includes(';')`).
  Telling it is a walk of every nested statement and TS type member:
  - `ProgramSemicolons::MarksStatements` with `semi: true`: code whose only `;` are empty statements prints none (`if (a) {};` prints `if (a) {}`). Loud
  - `ExpressionRoot::reads_as_statements`: a body's or a TS type literal's `;` becomes or stops being the only one
    (`foo(() => { a() })` under `semi: true`, `(foo as { a: 1, b: 2 }).bar`).
    Vue calls a reference or no longer does, or reports a rejected promise or no longer does. Silent, and rare (none in 2,350 real `.vue` files)
- `JsEmbeddedIn::inlines_code` prints a TS `as` / `satisfies` the code is without its parens (`(foo as any)`),
  which the host may put in code that reads it otherwise (Vue's cached handler `foo as any && foo as any(...args)` does not parse in a Vite build). Loud

Each kind's wrapper, checks and printing live in `print/embedded/`, one module per kind;
a host's new use is a new policy of a kind (Astro's frontmatter is a `Program`), or a new `JsRoot` variant and module there (Svelte's `{@const}`).
A host's syntax or markup in the code (Angular's pipe, Astro's `{a && <b>x</b>}`) reaches JS masked as code it parses;
its rules live in a `host_*` module there (see each module doc), each asked from one line where a generic printer decides (find them by `host_pipe::`, `host_markup::`, ...), never for a file.
A host fact is named by what the host reads (`JsEmbeddedIn::jsx_markup`), never by the host.
A printer writing the code as written goes through `host_markup::verbatim` / `printed_pieces`: a slice of `source_text()` prints the mask, and nothing catches it.

An embedded expression's root prints with the parsed `Program` as its parent, skipping its `ExpressionStatement`,
so no statement rule applies to it (no `;`, no ASI guard):

- A rule tells the root's parent by `JsFormatContext::is_embedded_root` (see its rustdoc); a walk up the ancestors ends at the `Program` as in any file
- Where the root needs a rule of its own, it asks `is_embedded_root`, commented "An embedded expression's root" (find them by either)
- A root the host reads as statements (`ExpressionRoot::reads_as_statements`) starts one, as an expression statement does (`parentheses::expression::starts_statement`):
  a leading `{`, `function`, `class` or `let[` prints in parens

For now, Svelte is formatted by Prettier, but its `<script>` goes through `prettier-plugin-oxfmt` (`format_with_session`), from `apps/oxfmt`'s `src/api/text_to_doc_api.rs`.

## Comments

Comments (and parentheses) are where a local fix has side effects; keep the rules below in view.
The MUST rules, the best-effort position and the compat tables live in FORMATTER_POLICY.md "Comment placement"; this section is their JS/TSX translation.
Prettier's attachment artifacts that relocate a comment across tokens are divergences to pin, never rules to emulate (DIVERGENCES.md#array-hole-comments, DIVERGENCES.md#type-alias-trailing-comment-move).

### Vocabulary

- Leading / trailing: the newline is the boundary, not the node's span.
  Trailing is the same-line run after content; a comment preceded by a newline is leading for what follows (`formatter/trivia.rs` module doc)
  - Never `Comment::position` APIs (e.g. `is_trailing()`): the parser sets it for codegen, not for formatter's requirement
- Deferred: left unprinted on purpose for a later pass (the next sibling's leading pass or the container's dangling pass)
- Claim: a pass prints a comment and advances the cursor past it
- Hide: a pass makes comments invisible to a sub-printer (`limit_comments_up_to`) so a later pass can print them
- Suppression: only ever `prettier-ignore` / `oxfmt-ignore`

### Mechanism

No attachment pass: the parser's sorted comment array is read through a cursor (`Comments`, `formatter/comments.rs`),
each node's generated `fmt` prints its leading and trailing runs (`formatter/trivia.rs`), and a claimed comment is never considered again.

- The cursor is monotonic: a printer claims every comment inside what it printed, or hides it deliberately;
  a comment left behind lands in a later pass's slot (moved) or is lost (the fixture fingerprint detects and fails)
- Two query families:
  - the cursor-based ones (`comments_before` and friends, the unprinted view) are for PRINTING
  - the position-based ones (`all_comments_*`) are for LAYOUT DECISIONS
- A decision evaluated more than once for a node (cached bodies, a re-entered `fmt`) must not depend on the cursor
  - A range inside the node's own span (between its members, before its closer) reads the same in both views
  - Whether the node prints a comment before it itself (no parent printed it first) is derived from the tree, not read off the cursor:
    a parent starting after the comment prints it as its leading comment, kept parentheses print those outside them
    (`leading_comments` in `print/union_type.rs`, a coupling to list below)
  - Or the parent asks only when it prints nothing between its decision and the node's print, so both asks see the same cursor (a coupling to list below)
- A parent hands a decision to a node by a position-keyed mark when the cursor cannot carry it (`mark_as_type_cast_node`, `mark_suppressed_after_operator`);
  marks are never cleared, node starts are unique

### Token classes

Three token classes decide a comment's freedom of movement:

- (1) Statement terminator: the `;` after statements and class members that `semi` option governs (added under ASI, dropped under `semi: false`).
  Formatter-owned, so the same-line trailing run moves behind it, block and line comments alike ("Moving behind a terminator (class 1)")
- (2) Separator and in-head terminator: list separators (`,`, interface / type literal members' `;` ⇄ `,`), the for-head's `;`s, a label's or a single-block case test's `:`.
  The comment stays before the token; only a same-line line comment rides its `line_suffix` past it (`for (a // c\n; b;)` -> `a; // c`, `foo // c\n: b();` -> `foo: // c` + break)
- (3) Delimiter: a body's `{` `}`, a head's `(` `)`, a call's argument `(` `)` and type argument `<` `>`, the `}`-to-keyword gap.
  User content: comments keep their side of it (FORMATTER_POLICY's best-effort position, applied here: "Head-body and operator gaps (class 3)")

Redundant expression parens are not delimiters: the formatter drops them and re-derives parens by its own rules, so any paren in the output is formatter-owned.

- A comment inside a dropped pair moves with the content's trailing run, behind the terminator, even across a re-printed pair
  - Never across a re-printed paren that ends up on its own line (the same-line comment keeps its line)
- The source pair stays user content only where a sub-printer claims it and prints the comment inside (the keeps table below)

### Moving behind a terminator (class 1)

The formatter's `;` is glued to the content.
A same-line comment between the content and the source `;` prints after the `;`, at every site, with or without a source `;` (ASI):
`foo /* c */;` and `foo /* c */` + newline both print `foo; /* c */`.
An own-line comment defers to the next leading pass and crosses only already-printed terminators (`;`, and the `)` of dropped or re-printed parens).

The only comment that stays before the `;` sits inside source parens that survive in the output;
which parens survive is the keeps table in `print/semicolon.rs` (`keeps_trailing_comment_inside_parens`, prettier#19263), a measured compat table.
The content bound for the move is the right edge walk there (`right_edge_leaf_end`).

Site specifics: return/throw's same-line-prefix dangling split (`ReturnAndThrowStatement`),
and the single-statement-body escape for deferred own-line comments in `Comments::get_trailing_comments` (`if (1) foo\n// c\n;`).

### Head-body and operator gaps (class 3)

A body's `{` `}` and a head's `(` `)` are delimiters, and an empty-statement body's `;` is content, not a terminator (see "Suppression"),
so a comment between a head and its body keeps its side of each, uniformly across constructs:

- same-line block comment stays inline (`while (x) /* c */ {`)
- same-line line comment keeps its line, forcing the `{` onto the next line (`while (x) // c` + break)
- own-line comment keeps its own line
- comments before a `}`-to-keyword gap (`else`/`catch`/`finally`/`while`) split at the keyword and keep their side
- comments around a module's `with` / `assert` keep their side of the keyword (`write_with_clause_keyword`), for an import/export and an ambient module alike

A call's callee-opener gap (callee to `?.`, `<` or `(`; `new`'s callee to `<`) follows the same policy (`FormatBeforeOpener` in `utils/statement_body.rs`, DIVERGENCES.md#callee-arguments-gap-comment),
except the gap is not bounded at the `(` for the type arguments and `new`'s callee, nor for a chain's computed-member, call, or optional-call callee:
they still claim comments across the `(` (`foo<T> // c` + break + `(a)` -> `foo<T>(a); // c`).
Bounding them also moves a same-line comment right after the `(` own-line (`f<T>( // eslint-disable-line`), as the opener rule (FORMATTER_POLICY) does.

The `as`/`satisfies` operator gap follows the same policy (`as_or_satisfies_expression.rs`, DIVERGENCES.md#binary-cast-own-line-comment), with two additions:

- the pre-operator slot is grammar-bounded (no line terminator may precede the operator, a multiline comment's interior counts),
  so once the expression's source parens are dropped, only same-line single-line block comments stay on the expression side;
  everything else normalizes to the type side so the output re-parses
- paragraph-like promotion: a line-ending multiline block goes own-line above the type.
  Declarators, assignments and type aliases reach the same outputs at `=` through `AssignmentLike` (DIVERGENCES.md#eol-comment-after-assign-colon);
  property keys and class fields keep it on the left;
  the head-body `write_*` helpers split on `preceded_by_newline` alone and do not promote
- a union type claims the after-operator comments itself, the same placement as after a type alias's `=` (`union_type.rs`);
  the operator side breaks only for a riding line comment before the operator.
  A suppressed union never runs that printer, so the cast site and `AssignmentLike` lay it out like any other type
- an assignment-like's `=` / `:` (`AssignmentLike`): the left side's trailing run stops at the operator (comments past it are hidden while it prints);
  a glued run ending in a line comment prints right after the operator (`operator_line_run`), a block-ending one leads the right-hand side;
  a line-ending single-line block before the operator trails the left side;
  with comments the left side deferred still pending, nothing glues (same as the cast site)

Implemented by the `write_*` helpers in `utils/statement_body.rs` and `FormatParenHeadExpression` (`print/mod.rs`);
their rustdocs cover how the head's generic trailing pass is kept from claiming the gap.

### Suppression

A suppression comment protects content; the token classes above still apply to what the node prints around it.

- Target: a trailing suppression comment counts like a leading one for every node (`is_span_suppressed` in the generated `fmt`), and the outermost node ending there claims it.
  The one exception to FORMATTER_POLICY's leading-only target, kept because Prettier honors it in JS/TS
- Placement and target are separate questions: a suppression line comment ending the `=` line (or a property's `:` line) keeps its line (printed right after the operator) and targets the right-hand side
- Statements, directives and class members: content verbatim, terminator per `semi` (`write_suppressed_statement`, `FormatClassElementWithSemicolon`, the directive list's fmt);
  a node without a terminator of its own prints its whole span.
  Prettier differs for some TS declarations (DIVERGENCES.md#suppressed-terminator-per-semi)
  - A statement is decided before its own generated `fmt`, so leading and trailing comments take one path and a pre-`export` decorator is inside the ignored range (`statement_span`)
  - A `for` head declaration has no terminator of its own and stays verbatim
- Expressions: `write_suppressed_expression` (`utils/suppressed.rs`) owns the whole sequence for expression-shaped nodes
  (the generated `fmt` and the arrow sequence-body site call it before anything of the node is printed),
  so a cast target keeps its source cast parens (`utils/typecast.rs`'s `write_suppressed_cast_target`) and in-paren comments print in place via the verbatim range

Accepted edge (semantically inert, idempotent):
the `semi: false` ASI guard is decided from the guarded statement alone, never from the previous statement's output.
Sound because no statement leaves its own trailing `;` (a suppressed one hands it back to the formatter),
except a verbatim empty-statement body (`with (1) ;`, that `;` IS the body, i.e. content), where guard plus verbatim `;` re-parse as one extra inert `EmptyStatement`.

### Comments and layout

`uniform-rule (comment presence never changes layout)` (FORMATTER_POLICY, reason (3)) is about which layout rule applies, not about identical output:

- A line comment rides a `line_suffix` and takes no width;
  an inline block comment takes width like any token, so it can change what fits
- Where Prettier lets a comment switch the rule and we follow it, the sites are a compat table (FORMATTER_POLICY "Comment placement")

Hugging (content glued to its opener, a union printed inline) is such a table.
A same-line block comment right before the hugged content, pinned in `tests/fixtures/ts/comments/hug-block-comment.ts`:

- stops the hug: a sole object or array argument, a last-argument arrow, a sole object-pattern parameter
- keeps the hug: an object type after a `:` (parameter, return type), a sole type argument, the right side of `=`

A negated logical statement-head condition (`if (!(`), pinned in `tests/fixtures/js/if/negated-logical-condition.js`:

- a comment of its own outside its parens stops the hug, a same-line block comment included
  (a line or line-ending comment needs the head's break anyway, or the condition prints from column 0)
- a comment inside its parens keeps the hug

A union that hugs (`{ ... } | null`), pinned in `tests/fixtures/ts/union/hug-comments.ts`:

- a member's comment stops the hug, and the union expands like any other (DIVERGENCES.md#union-annotation-flat-retry)
- a single-line block comment right before the union, on its line, is the first member's
  (`| /* c */ A`, DIVERGENCES.md#union-leading-pipe-comment-normalization),
  with a dropped `(` in between too (DIVERGENCES.md#union-hug-comment-before-dropped-paren)
- a line-ending or multiline comment before the union stays before it, and keeps the hug

### Couplings to keep in step

Each item pairs a decision with the site that acts on it, on purpose.
No assert catches drift, so change both and pin the change in a fixture.
The second line of each item is the drift symptom.

- keeps table: `keeps_trailing_comment_inside_parens` (statement side) ⇄ `write_trailing_comments_inside_parens` (expression side),
  plus its arrow-body slice `arrow_body_keeps_trailing_comment_inside_parens`
  - a comment silently lands elsewhere
- right edge walk: `right_edge_leaf_end` (the content end above, `container_inlines`) ⇄ the printers leaving their right edge child's comments to the outermost trailing pass
  (`write_right_edge` on a conditional's alternate, a binary's right operand and an arrow's expression body)
  - a line comment in dropped parens breaks a group on the first pass only (not a fixpoint)
- terminator set: `Comments::has_semicolon_or_closing_paren_in_range` (does the run move) ⇄ `lines_after_skipping_terminators` (deferred break measurement)
  - a deferred comment's blank lines miscounted
- suppressed content end: `suppressed_statement_content_end` ⇄ the reprint's `;` sites (`FormatContentWithSemicolon` / `OptionalSemicolon`);
  same terminator, NOT the same content end (see its rustdoc)
  - a suppressed statement's `;` differs from the reprint's
- `is_node_suppressed`: the import sorter's partition test ⇄ the printer
  - a suppressed import is a boundary to one and not the other
- `limit_comments_up_to` after `has_trailing_suppression_comment`
  - the node loses its suppression
- any site printing a statement outside the generated `Statement` fmt (an `if` consequent before `else`) asks `write_suppressed_statement` first
  - the generic verbatim path prints the source `;` regardless of `semi`
- `AssignmentLike::right_start` (the node `mark_suppressed_after_operator` keys on) ⇄ the `span().start` that node's generated `fmt` asks `is_suppressed` with
  - the right-hand side after `= // prettier-ignore` is reformatted
- `union_prints_itself` (the layout arms of `AssignmentLike` and the cast site) ⇄ the union's generated `fmt` suppression check
  - a suppressed union prints from column 0, its leading comment hoisted onto the operator's line
- the union's leading comments derived from the tree (`leading_comments` in `print/union_type.rs`) ⇄ what its parents print before it
  (their generated `fmt`'s leading pass, kept parentheses, `AssignmentLike`'s operator line run);
  `TSUnionType::write` asserts in debug builds that the first member's comment is the one left to print
  - a new parent that prints the comments before a union another way (no leading pass of its own, a claim of its own) fires the assertion
- `alias_union_hugs` and `alias_union_breaks_after_operator` asked by `AssignmentLike::layout` ⇄ asked again by `TSUnionType::write`:
  the layout returns `BreakAfterOperator` before asking when it prints the operator's line run, the only comments it prints in between
  - the `=` is laid out for one answer and the union prints the other (hug or expand, who indents)
- `Comments::is_quiet` (the generated `fmt` fast path) ⇄ the bound of `get_trailing_comments` (the parent's end), `is_span_suppressed`, `classify_type_cast`
  - a comment near no other one is dropped or misplaced

## Known issues

Meant to be fixed, deferred (FORMATTER_POLICY "Fixing").

### Comments

- A type annotation's `:` has no operator-line rule of its own: after `let a: // c` the type prints from column 0 (Prettier too),
  while `type A = // c` breaks + indents (`AssignmentLike`) and only a union indents itself there (`union_type.rs`).
  The fix is the `=` rule at the `TSTypeAnnotation` site (break + indent after a line comment), which also aligns a suppressed union with `type =`
- A line comment right after the `<` of a hugged single type argument keeps the unbreakable hug: `f<// c` + break + `T>()` prints `T` at column 0.
  Breaking the hug moves the comment own-line, per the opener rule (FORMATTER_POLICY), as Prettier prints
- An own-line comment right after a kept union's `(` prints outside it (`keyof (` + break + `/* c */ X | null)` -> `keyof /* c */ (X | null)`),
  so its next node changes (a `prettier-ignore` there would target `(X | null)`, not `X`; `outer_leading_comments_len`); Prettier keeps it inside, behind the first `|`.
  The hug decision follows that placement (`first_member_comment`), so a fix changes both
- An own-line block comment before a conditional's `?` (`cond` + break + `/* c */` + break + `? a : b`) prints after the `?` with the consequent on the next line, then joins on a second pass: not a fixpoint (Prettier too)
- A trailing comment in a short JSX arrow body's parens (`x = (a) => (<div /> /* c */)`) or a `;`-less return argument whose parenthesized binary fits flat
  settles only on the second pass, not a fixpoint (shared with upstream): whether the parens survive is a group-fit decision, unknown when the content end is chosen (DIVERGENCES.md#paren-comment-fixpoint)
- A line comment moved behind the `;` from dropped parens joins a line comment already there, merging two comments into one (Prettier too):
  `x = (b // inner` + break + `); // outer` -> `x = b; // inner // outer`, a `return` argument too.
  The fix keeps a break between them (the moved one, or the one already there, goes own-line)
- A line comment in an arrow's assignment body parens (`x = () => (a = b // c` + break + `);`) prints outside the kept parens and breaks after `=>` on the first pass only, not a fixpoint (Prettier is stable there):
  the right edge walk stops at that body per the keeps table (`arrow_body_keeps_trailing_comment_inside_parens`), which holds for block comments only
- The right edge walk (`right_edge_leaf_end`) does not go into a TS `as` / `satisfies` type, and nothing handles the left edge,
  so a line comment there settles only on the second pass, not a fixpoint (Prettier too):
  `y = a + (b as (T // c` + break + `));` breaks after `y =`, `{(` + break + `// c` + break + `a) + b}` glues `a + b` after the comment in the container
- A comment in dropped parens inside parens a node prints of its own stays inside them (`write_right_edge`), then moves past them on the second pass (Prettier too):
  `(a + (b /* c */)).c` -> `(a + b /* c */).c` -> `(a + b) /* c */.c`.
  Moving it on the first pass is right only where nothing outside moves it again: a `return`'s parens or a `;` do (`return !!(a & (b /* c */))` would not settle)

### Layout

- A type predicate's object type is not a fixpoint: `function f(x: unknown): x is { ... } {}` breaks the parameters on the first pass
  and rejoins them on the second (Prettier too); a plain return type (`): { ... } {}`) is stable
- Only a member expression superclass without type arguments moves `extends` to the next line (`should_group`, prettier#18325);
  any other breaks inside itself, so `class X extends a.B<T> {}` overflows when neither `a.B` nor `<T>` can break (Prettier too).
  Moving it always is worse: a superclass breaking inside anyway only gets indented deeper (`extends Modal<` + break + ... + `>` + break + `{`).
  The fix moves it only when it then fits, a fits check in the class head

### Embedded languages

- A `${` split across embedded texts is escaped only when the two sit in one slice with tags between (`NextText::first`):
  a JSX `$` then `{x}` in an html-in-js `<script type="text/babel">` (a fill soft line and interned content between) loses its `\`,
  and so does a `{` after conditional content or a line suffix.
  The fix escapes a `$` whenever a `{` may print next, looking into interned and `BestFitting` content (any variant):
  a soft line, the end of interned content (shared, so no continuation to carry), conditional content and a line suffix count as may,
  as an unneeded `\$` still reads `$`
- Tailwind classes in a cooked template (html-in-js, an Angular `template`) are sorted at print time, after the IR is escaped:
  a `\` or backtick in a class (`content-['\201C']`) prints unescaped.
  The fix escapes the classes a dispatch added after sorting (a post-sort rewrite the host registers in the session),
  or, with no core change, writes such a class list as escaped text, unsorted
- Markdown-in-js doubles the backslashes before a backtick within one text only: a run split from its backtick across texts is not doubled.
  The fix doubles them across texts adjacent with tags between; where it cannot tell (a soft line between), the template prints as written:
  an unneeded doubling would change the Markdown, unlike an unneeded `\$`

## Verification

### Fixture tests

See `tests/README.md` for the full workflow.

```sh
# Run all fixtures tests
cargo test -p oxc_formatter --test mod
# Run a subset by module path (directory structure = module hierarchy)
cargo test -p oxc_formatter fixtures::js::comments
```
