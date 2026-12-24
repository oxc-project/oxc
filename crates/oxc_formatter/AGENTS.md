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

## Source line breaks

The layout is decided from the AST and the comments, never from the line breaks of the source:
the same code prints the same, whoever (or whatever) wrote it.

- Reading one is safe only where the formatter never adds one itself, so it is the author's for sure:
  a template's content, a blank line, the breaks around a comment
  - Between the items of a list, only the blank line behind the `,` counts (DIVERGENCES.md#argument-blank-line-before-comma)
- The break after the `{` of an object or a mapped type (`objectWrap: "preserve"`) and after a decorator are read for Prettier compatibility only.
  The formatter adds these too, so a second pass cannot tell its own from the author's: no new default of this kind, only an option
- A break read this way is printed again at the same place, and decides no other layout.
  An object too long for its line prints the same with or without it.
  Violated by a member chain and by a single parameter ("Known issues")
- Between pass 1 and pass 2, a break outside this list is no reason to choose pass 1
- A request for a more readable layout is met by a rule on the content first.
  An option keeping the author's breaks comes after: its output depends on who wrote the code, and it adds no break to code written on one line

## Comments

Comments (and parentheses) are where a local fix has side effects; keep the rules below in view.
The MUST rules, the best-effort position and the compat tables live in FORMATTER_POLICY.md "Comment placement"; this section is their JS/TSX translation.
To tell a bug from a placement: a comment lost, reordered, changing on a second pass, or losing what it binds to breaks a MUST.
Everything below about which side of a token a comment prints on is best effort, unless the item names a binding or a fixpoint.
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
- A parent hands a decision to a node by a position-keyed mark when the cursor cannot carry it (`mark_as_type_cast_node`, `carry_suppression`);
  marks are never cleared, node starts are unique
  - The one for a block of a node's kept parens is set only while the block prints (`set_paren_block`):
    the node's `write` reads it instead of asking the source again, as a quiet node prints no block whatever comments are around it

### Comments inside a small construct

A comment ending its line around a token glued to what follows it:

- Around a `.` (a member expression, a type's or a namespace's `A.B`, `import.meta`): keeps its line, before the `.` (`write_dotted_right`)
- Behind a `...`: goes before it, as in a JSX spread (`write_spread_token`), except one binding to the operand (`Comments::is_binding_comment`)
- Behind a prefix `++` / `--`: in parens around the operand, which wrap what is on several lines, as behind a `yield` or a `return`.
  One on the operand's own line adds none (`++/* c */ a`): a comment is no reason for parens, except behind a unary operator (`!(/* c */ a)`), kept as in Prettier
- Inside a JSX tag's name (`a.b`, `a:b`), which reads as one word: behind it (`write_tag_name`)

A block comment ending its line behind other tokens:

- Behind a `,`: stays behind it, whether the list breaks or not (DIVERGENCES.md#comma-comment-side).
  Whoever writes the `,` of a list writes it (`write_comments_behind_comma`), the element's trailing pass leaves it.
  A suppression too, though it targets the element before it ("Suppression")
  In numbers that fill the lines it ends the fill (`ArrayLayout::Fill`), so it still ends its line once the array breaks: the only list that keeps that break
- Behind a binary operator, `|`, `&`, or a `?` or `:` on the line of what is before it: goes before the operator, as in Prettier,
  except a pure annotation or a type cast, which stays before the operand and keeps the break after it where the expression breaks:
  the layout around it (`has_leading_own_line_comment`) reads that break, so one that prints beside is not a fixpoint

Around the `?` or `:` of a conditional that breaks, any comment on its own line, or behind an operator starting its line, prints behind the operator
and keeps the break after it, line and block alike (`write_branch_comments`, DIVERGENCES.md#conditional-operator-own-line-comment).
Never before the operator: a parser attaches it to the test there (`/* istanbul ignore next */` loses the branch).
Only a pure annotation or a type cast stays before it: it binds to nothing there, and would bind to the branch from behind (`write_operator`)

Behind a comment ending its line, the rest of an expression (`.b`, `[b]`, `(b)`, `<T>(b)`, a template) is indented, and the comment is no reason to break after the `=`
(`write_tail_behind_opener_comments`, DIVERGENCES.md#member-line-comment-indent).
A type behind a comment ending the line of its operator or keyword (`:`, `=>`, `is`, `keyof`, `extends`) is indented too (`write_behind_operator`), one level deeper than the `?` in a conditional type (a union indents itself, at the level of the `?`)

### Token classes

Three token classes decide a comment's freedom of movement:

- (1) Statement terminator: the `;` after statements and class members that `semi` option governs (added under ASI, dropped under `semi: false`).
  Formatter-owned, so the same-line trailing run moves behind it, block and line comments alike ("Moving behind a terminator (class 1)")
- (2) Separator and in-head terminator: list separators (`,`, interface / type literal members' `;` ⇄ `,`), the for-head's `;`s, a label's or a single-block case test's `:`.
  The comment stays on its side of the token (behind an interface / type literal member's when the source has none);
  crossing it would make the comment the next item's (`{ a: string /* c */; b: number }` -> `/* c */ b`);
  only a same-line line comment before it rides its `line_suffix` past it (`for (a // c\n; b;)` -> `a; // c`, `foo // c\n: b();` -> `foo: // c` + break)
- (3) Delimiter: a body's `{` `}`, a head's `(` `)`, a call's argument `(` `)` and type argument `<` `>`, the `}`-to-keyword gap.
  User content: comments keep their side of it (FORMATTER_POLICY's best-effort position, applied here: "Head-body and operator gaps (class 3)")

Redundant expression parens are not delimiters: the formatter drops them and re-derives parens by its own rules, so any paren in the output is formatter-owned.
A comment leaves a source pair only because the pair is dropped (DIVERGENCES.md#paren-comment-fixpoint):

- A comment inside a source pair the output keeps (decided from the AST: `needs_parentheses`, a unary's own, a JSDoc cast) stays inside it, at both edges
  (DIVERGENCES.md#kept-paren-comment-position): same-line block comments inline (`block_comments_inside_source_parens`),
  with a line or own-line one among them the pair prints as a block (`paren_block_start`, `write_in_kept_parens`)
  - Not the parens around an object as an arrow's body, nor a type's: a line comment there rides past the `)`
  - A parent claims only the ones outside (`outer_comments_end`). A `return` / `throw` adds no pair for those inside,
    so every path that prints the pair must keep them there, the suppressed one too (`split_comments_at_own_paren`): outside, one ending its line ends the statement
- A comment inside a dropped pair joins the content's trailing run, behind the terminator right after it
- Parens re-printed only when the content breaks (group-fit):
  - a `return` / `throw` argument's hold the comment when they break, and it goes behind the `;` when they fit (the statement prints both places)
  - a JSX element's never hold a same-line block comment, it goes behind the terminator either way:
    the statement printing the `;` is not the one printing the parens
- Parens the formatter adds (no source pair) never take a comment in, except one binding to what follows it (next item)
- The left edge: a comment inside a dropped pair leads the outermost node starting at that edge, outside the parens added to it
  (`left_edge_comments_start`, DIVERGENCES.md#left-edge-paren-comment).
  One that binds to what follows it (`Comments::is_binding_comment`: a pure annotation, a type cast, a suppression) stays right before it, inside the added parens

### Moving behind a terminator (class 1)

The formatter's `;` is glued to the content.
A same-line comment between the content and the source `;` prints after the `;`, at every site, with or without a source `;` (ASI):
`foo /* c */;` and `foo /* c */` + newline both print `foo; /* c */`.
An own-line comment defers to the next leading pass and crosses only already-printed terminators (`;`, and the `)` of dropped or re-printed parens).

The only comment that stays before the `;` sits inside source parens that survive in the output ("Token classes" above).
The content bound for the move is the right edge walk (`right_edge_leaf_end` in `print/semicolon.rs`), which stops at such a pair.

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
  - Not a function's parameters or return type: behind them it is for what follows, the return type or the body.
    Any one between a head and its body targets the body (`write_head_body_separator`)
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
- Whether a line comment still waits for the end of its line is the printer's to know: a soft line in between may have broken.
  Never decide it by reading back the written IR (`interned` and `best_fitting` content hides from a flat scan) or from the source:
  - Whoever writes one as a `line_suffix` leaves a mark (`Comments::set_comment_may_wait`), where a line certainly ends clears it
  - What prints behind the mark states what to do if one waits: `LineSuffix::apart`, `LineSuffix::in_place`, `line_suffix_boundary().ends_line()`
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

- kept source pairs: `paren_block_start` and `block_comments_inside_source_parens` (what a pair holds) ⇄ `kept_source_parens_end` (the right edge walk stops)
  ⇄ `write_in_kept_parens` and `write_comments_inside_source_parens` (the generated `fmt` prints them)
  ⇄ `outer_comments_end` (what is left to print before the `(`: an operator's left operand, a conditional's branch, a `return`)
  ⇄ the printers indenting inside their own parens (a binary, a conditional, `as`, `await`), which leave it to the block;
  a parent's own parens: `arrow_body_keeps_trailing_comment_inside_parens` ⇄ `write_trailing_comments_inside_parens`
  - a comment silently lands elsewhere
- right edge walk: `right_edge_leaf_end` (the content end above, `container_inlines`) ⇄ the printers leaving their right edge child's comments to the outermost trailing pass
  (`write_right_edge` on a conditional's alternate, a binary's right operand and an arrow's expression body)
  - a line comment in dropped parens breaks a group on the first pass only (not a fixpoint)
- left edge walk: `left_edge_comments_start` (the generated `fmt` prints a node's leading comments up to there)
  ⇄ `expression_comments_start` (a layout decided before the expression prints), never `span().start`
  ⇄ `outer_comments_end` (a parent printing them in front of a token of its own: a unary, a JSX spread, an arrow)
  - a comment in dropped parens changes the layout on the second pass only (not a fixpoint)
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
- `AssignmentLike::right_start` (the node `carry_suppression` keys on) ⇄ the `span().start` that node's generated `fmt` asks `is_suppressed` with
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

- An own-line comment right after a kept union's `(` prints outside it (`keyof (` + break + `/* c */ X | null)` -> `keyof /* c */ (X | null)`),
  so its next node changes (a `prettier-ignore` there would target `(X | null)`, not `X`; `outer_leading_comments_len`); Prettier keeps it inside, behind the first `|`.
  The hug decision follows that placement (`first_member_comment`), so a fix changes both
- A suppression line comment binding to the left operand only, inside parens we add (`((` + break + `// prettier-ignore` + break + `a) && b) || c`), is not a fixpoint:
  it prints right after the `(`, where a second pass suppresses the whole of the parens and indents it (`write_suppressed_expression`)
- A line comment before the `;` of a body nested in a `do` (`do if (a) b() // c` + break + `; while (d)`) breaks after the `do` on the second pass only, not a fixpoint:
  `riding_line_comment` excludes a do-while's own body, not one nested in it
- A second comment behind the `;` of a do-while's body (`do b // c` + break + `; // d` + break + `while (e)`) is indented as the body on the first pass only, not a fixpoint
- Two comments around a member's `.` or `[` at an uncommon place, not a fixpoint:
  `a // c` + break + `?.b?./* d */[c](e);`, an own-line one before `[` in an optional chain, one around the `.` of `import.meta`,
  one before and one behind the `.` of `import("x").A`, or the `,` of a sequence (`for (a // c` + break + `, /* d */` + break + `b;;) {}`), which only changes its indent
- A comment kept right behind the `(` of an arrow chain called at once (`(/* c */ (a) => (b) => c)()`) ends that line where the chain breaks,
  so a second pass prints the parens as a block, not a fixpoint: the chain indents itself inside the parens, behind the comment
- A block comment before the `)` of an expression kept in parens in a `for (;;)` slot or a `case` prints outside them (`for (;(x = y /* c */);)`)
- A blank line before a comment in an argument's dropped parens (`f(a, (` + blank line + `/* c */ b))`) breaks the arguments on the first pass only, not a fixpoint
- A line-ending block comment after a `<T>` assertion joins the type, not a fixpoint
- A block comment on the line of a `for` head's `in` / `of` behind a break (`for (a` + break + `/* c */ of b)`) prints behind it
- A comment between an import's or export's `}` and its `from` prints behind the `from` (`import { a } /* c */ from "a"` -> `import { a } from /* c */ "a"`),
  neither its source side nor Prettier's place (`{ a /* c */ }`)
- A line comment right behind the `(` of a cast (`/** @type {T} */ (// c` + break + `a.b)()`) drops the cast's parens at some places
  (a callee or a member chain's head, an arrow's body), and one before that `(` everywhere: the cast is lost, and what follows is indented on the second pass only
- A type cast comment on what is no cast becomes one where parens are added right behind it (`a ? b : /** @type {T} */ c() && d || e`), or in an argument list's gap (`a /** @type {T} */ (// c` + break + `b)`)
- A comment in the dropped parens at the right edge of a kept pair (`(a + (b` + break + `/* c */` + break + `)).d`) breaks the pair on the first pass only, not a fixpoint,
  and one behind a line comment there leaves the pair (`(a + (b // c` + break + `) /* d */).e`)
- A pure annotation with a line comment behind it, in parens we add (`a ? /* @__PURE__ */ // c` + break + `b() ?? c : d`), prints them as a block on the second pass only, not a fixpoint
- With `semi: false`, the guard `;` goes between a pure annotation and the `(` of what it is for (`/* @__PURE__ */ (a || b)()`): it is lost
- A suppression comment behind a `,` that ended its line targets the next element once the list fits on one line, not a fixpoint:
  `f(a  + 1, /* prettier-ignore */` + break + `b)` -> `f(a  + 1, /* prettier-ignore */ b)`
- A suppression comment in the source parens around an expression, at uncommon places:
  - before a function called in parens around the whole call (`(// prettier-ignore` + break + `function () {}())`), the call prints verbatim without parens: invalid code
  - with `semi: false`, before the head of a chain (`;(// prettier-ignore` + break + `[a,   b]).c()`), it trails the guard `;`, where it suppresses nothing on the second pass
  - before a default value's or an assignment's `=` (`[a,b] // prettier-ignore` + break + `= c`), it moves behind the `=` and is for the value on the second pass
- The parens limiting a pure annotation (DIVERGENCES.md#pure-annotation-parens) are dropped where more parens are between it and its target
  (`(/* @__PURE__ */ (a())).b()`), and around what is no call, member or name (`(/* @__PURE__ */ import("x")).then()`)
- A line comment around a JSX attribute's `=` (`<a b= // c` + break + `"d" />`) moves behind the element, and past the parens added for it on a second pass, not a fixpoint
- A block comment on the line below a line comment that did not break the line (`import a, // c1` + break + `{ b /* c0 */, c } from "c"`, `A[ // c1`, `A & // c1`)
  waits behind it, moves behind the statement, and loses its indent on the second pass, not a fixpoint
- A bundler annotation before a statement's `;` (`b() /* @__PURE__ */;`) prints behind the `;`, and leads the next statement on the second pass, not a fixpoint
- A line-ending comment between a JSX `<` and the name (`<A` with `/* c */` + break before the `A`) breaks the attributes on the second pass only, not a fixpoint
- An own-line or line comment beside another one, not a fixpoint: after a multiline block comment in a kept conditional test (`x = (/* c1` + break + `*/ a ? b : c) // c0` + break + `? d : e`),
  before and behind the `from` of an import, before a `.` in a namespace's name
- A comment that changes the layout or its side, stable:
  - a line comment in the empty parameters of a last-argument function stops the hug, unlike in a first argument's (DIVERGENCES.md#first-argument-dangling-comment-hug)
  - a leading comment gives a `return` / `throw` assignment two pairs of parens (`return (` + break + `// c` + break + `(a = b)` + break + `);`)
  - a block comment before the `(` of a returned sequence, or between `?.` and an empty `()`, moves into the parens
  - a block comment behind a mapped type's `:` moves back into the `[...]`
  - a block comment in `import a = require(/* c */ "a")` breaks its parens
  - a line comment behind the last `implements` type leaves its line when the heritage breaks
  - a comment before a call's `!` does not break the member chain, as the same comment without the `!` does
- A suppression comment ending the line of a JSX chain's `:` (`a ? <b /> : // prettier-ignore` + break + `<d   />`) targets the consequent
- The right edge walk (`right_edge_leaf_end`) does not go into a TS `as` / `satisfies` type,
  so a line comment there settles only on the second pass, not a fixpoint (Prettier too):
  `y = a + (b as (T // c` + break + `));` breaks after `y =`

- Two comments at one place inside a type, at uncommon places, not a fixpoint: `let a /* c */ // d` + break + `: B`,
  a block comment before the `)` of a kept union that breaks (`(A // c` + break + `| B /* d */)[]`), around the `(` of `import a = require(...)`
- An own-line comment before the `)` of a kept type at the end of a statement (`type A = B & (C | D` + break + `// c` + break + `);`), or behind a suppressed one, loses its indent on the second pass, not a fixpoint
- An own-line block comment before the type in a template literal type's `${` joins it on the second pass only
- An own-line comment in the dropped parens at the left edge of a conditional type (`type A = (` + break + `// c` + break + `B) extends C ? D : E`)
  breaks the conditional on the first pass only, and one there in the added parens of an array's element (`((` + break + `// c` + break + `B | D) & C)[]`) stays glued to the `(`

### Layout

- Prettier's output is not followed yet, found by its conformance fixtures:
  - an identifier `await` at the start of a statement has no parens (`(await)(1)`, prettier/prettier#20041)
  - `Boolean?.(a || b)` is laid out as `Boolean(a || b)`, which Prettier excludes on purpose (prettier/prettier#18087)
  - an instantiation expression has parens only where a binary operator needs them (`(make<T>) * y`, prettier/prettier#20351, prettier/prettier#20454)
  - a cast callee of `new` that breaks does not take its own lines inside its parens (`new (a.b as P)()`, prettier/prettier#18507)
  - an expression that breaks in a `test.each` table prints from column 0, as its cell is one raw text
- A preserved object break decides the layout around it, so an object that does not fit is not a fixpoint (Prettier too):
  - in the last call of a member chain, the chain splits on the first pass and joins on the second (oxc#27185, which holds the options)
  - in the return type of a function with one parameter, the parameters do (oxc#26240)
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
