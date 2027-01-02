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
- Known limitation, left as the plugin does since nobody writes them and a fix would have to list every such place:
  a string that is no class list sorts (`a === "p-4 flex"`, `a["p-4 flex"]`), and so does a class glued to its neighbor (`"p-4 flex" + "-col"`)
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

## Source line breaks

The layout is decided from the AST and the comments, never from the line breaks of the source:
the same code prints the same, whoever (or whatever) wrote it.

- Reading one is safe only where the formatter never adds one itself, so it is the author's for sure:
  a template's content, a blank line, the breaks around a comment
  (but the one behind a block comment in the middle of a line, FORMATTER_POLICY.md "Comment placement" E6)
  - Between the items of a list, only the blank line behind the `,` counts (DIVERGENCES.md#argument-blank-line-before-comma)
- The break after the `{` of an object or a mapped type (`objectWrap: "preserve"`) and after a decorator are read for Prettier compatibility only.
  The formatter adds these too, so a second pass cannot tell its own from the author's: no new default of this kind, only an option
- A break read this way is printed again at the same place, and decides no layout but what it takes to print it:
  a blank line between the items of a list breaks the list.
  An object too long for its line prints the same with or without it.
  Violated by a member chain and by a single parameter ("Known issues")
- Between pass 1 and pass 2, a break outside this list is no reason to choose pass 1
- A request for a more readable layout is met by a rule on the content first.
  An option keeping the author's breaks comes after: its output depends on who wrote the code, and it adds no break to code written on one line

## Comments

Comments (and parentheses) are where a local fix has side effects; keep the rules below in view.

- What must hold, and what is best effort: FORMATTER_POLICY.md "Comment placement". This section is its JS/TSX translation
- Where a comment differs from Prettier, with examples: DIVERGENCES.md
- How it works: the module docs of `formatter/comments.rs` (the cursor, which query to ask), `formatter/trivia.rs` (leading, trailing, dangling)
  and `utils/typecast.rs` (JSDoc casts), then the rustdoc of the function at hand

To tell a bug from a placement: a comment lost, reordered, changing on a second pass, or losing what it binds to breaks a MUST.
Everything below about which side of a token a comment prints on is best effort, unless the item names a binding or a fixpoint.
Prettier's attachment artifacts that relocate a comment across tokens are divergences to pin, never rules to emulate (DIVERGENCES.md#array-hole-comments, DIVERGENCES.md#type-alias-trailing-comment-move).

### Vocabulary

- Leading / trailing: the newline is the boundary, not the node's span.
  Trailing is the same-line run after content; a comment preceded by a newline is leading for what follows
  - Never `Comment::position` APIs (e.g. `is_trailing()`): the parser sets it for codegen, not for formatter's requirement
- Deferred: left unprinted on purpose for a later pass (the next sibling's leading pass or the container's dangling pass)
- Claim: a pass prints a comment and advances the cursor past it
- Hide: a pass makes comments invisible to a sub-printer so a later pass can print them
- Bind: a comment is for what is right behind it (`Comments::is_binding_comment`)
- Suppression: only ever `prettier-ignore` / `oxfmt-ignore`

### Around a token inside an expression or a type

A comment ending its line, around a token glued to what follows it:

- Around a `.` (`a.b`, a type's or a namespace's `A.B`, `import.meta`): keeps its line, before the `.`
- Behind a `...`: goes before it, except one binding to the operand
- Behind a prefix `++` / `--`: in parens around the operand where that breaks, as behind a `yield` or a `return`
- Inside a JSX tag's name (`a.b`, `a:b`), which reads as one word: behind it

One that breaks no line is no reason for parens (`++/* c */ a`), except behind a unary operator (`!(/* c */ a)`), kept as in Prettier.

A block comment ending its line stays on its side of any other token:

- Behind a `,`: whether the list breaks or not (DIVERGENCES.md#comma-comment-side).
  A suppression too, though it targets the element before it ("Suppression").
  The break behind it is kept only in an array of numbers that fills its lines, once that breaks
- Before the `(` of a call or a parameter list, the `<` of a type list, a `?.` or the `:` of a type annotation: the break behind it is dropped
- Behind an operator, a keyword or an opener that an operand follows: the break behind it is the layout's, and dropped
  (FORMATTER_POLICY.md E6 with its exceptions, DIVERGENCES.md#mid-line-block-comment)

In a conditional that breaks, a comment alone on its line around the `?` or `:` prints behind the operator and keeps its break
(DIVERGENCES.md#conditional-operator-own-line-comment).
Alone on its line before the operator, a parser would attach it to the test (`/* istanbul ignore next */` loses the branch).
One at the end of the line of the test or the consequent stays there.

Behind a comment ending its line, the rest of an expression (`.b`, `[b]`, `(b)`, a template) or of a type is indented,
and the comment is no reason to break after the `=` (DIVERGENCES.md#member-line-comment-indent).

### Token classes

Three token classes decide a comment's freedom of movement:

- (1) Statement terminator: the `;` after statements and class members that `semi` option governs (added under ASI, dropped under `semi: false`).
  Formatter-owned, so the same-line trailing run moves behind it, block and line comments alike ("Moving behind a terminator (class 1)")
- (2) Separator and in-head terminator: list separators (`,`, interface / type literal members' `;` ⇄ `,`), the for-head's `;`s, a label's or a single-block case test's `:`.
  The comment stays on its side of the token (behind an interface / type literal member's when the source has none);
  crossing it would make the comment the next item's (`{ a: string /* c */; b: number }` -> `/* c */ b`);
  only a same-line line comment before it rides past it (`for (a // c\n; b;)` -> `a; // c`, `foo // c\n: b();` -> `foo: // c` + break)
- (3) Delimiter: a body's `{` `}`, a head's `(` `)`, a call's argument `(` `)` and type argument `<` `>`, the `}`-to-keyword gap.
  User content: comments keep their side of it (FORMATTER_POLICY's best-effort position, applied here: "Head-body and operator gaps (class 3)")

Redundant expression parens are not delimiters: the formatter drops them and re-derives parens by its own rules, so any paren in the output is formatter-owned.
A comment leaves a source pair only because the pair is dropped:

- In a pair the output keeps, it stays inside, at both ends, in a block when it needs a line of its own (DIVERGENCES.md#kept-paren-comment-position)
  - Not in the parens around an object as an arrow's body, nor a type's: a line comment there rides past the `)`
  - Not at the left end of an arrow body's: before the `(` (DIVERGENCES.md#left-edge-paren-comment)
- In a dropped pair, it goes with the content: behind it and its terminator at the right end (DIVERGENCES.md#paren-comment-fixpoint),
  before the outermost node starting there at the left end (DIVERGENCES.md#left-edge-paren-comment)
- In a pair printed only when the content breaks (a `return` / `throw` argument's, a JSX element's): DIVERGENCES.md#paren-comment-fixpoint
- Parens the formatter adds (no source pair) never take a comment in, except one binding to what follows it, which stays right before it
  (DIVERGENCES.md#cast-comment-inside-added-parens)

### Moving behind a terminator (class 1)

The formatter's `;` is glued to the content.
A same-line comment between the content and the source `;` prints after the `;`, at every site, with or without a source `;` (ASI):
`foo /* c */;` and `foo /* c */` + newline both print `foo; /* c */`.
An own-line comment defers to the next leading pass and crosses only already-printed terminators (`;`, and the `)` of dropped or re-printed parens).

The only comments that stay before the `;`: one inside source parens that survive in the output ("Token classes" above),
and a class's index signature's (`[k: string]: B /* c */;`), as in an interface.

### Head-body and operator gaps (class 3)

A body's `{` `}` and a head's `(` `)` are delimiters, and an empty-statement body's `;` is content, not a terminator (see "Suppression"),
so a comment between a head and its body keeps its side of each, uniformly across constructs:

- same-line block comment stays inline (`while (x) /* c */ {`)
- same-line line comment keeps its line, forcing the `{` onto the next line (`while (x) // c` + break)
- own-line comment keeps its own line
- comments before a `}`-to-keyword gap (`else`/`catch`/`finally`/`while`) split at the keyword and keep their side
- comments around a module's `with` / `assert` keep their side of the keyword, for an import/export and an ambient module alike

The same policy holds for:

- The gap between a callee and its `?.`, `<` or `(`, in a chain, with type arguments and for `new` too (DIVERGENCES.md#callee-arguments-gap-comment).
  A line comment right behind the `(` gets its own line, by the opener rule (FORMATTER_POLICY)
- The gap around an `as` / `satisfies` (DIVERGENCES.md#binary-cast-own-line-comment)
  and around the `=` / `:` of an assignment, a declarator or a property (DIVERGENCES.md#eol-comment-after-assign-colon),
  but the operator starts no line: a line or an own-line comment before it goes behind it

### Suppression

A suppression comment protects content; the token classes above still apply to what the node prints around it.

- Target: a trailing suppression comment counts like a leading one for every node, and the outermost node ending there claims it.
  The one exception to FORMATTER_POLICY's leading-only target, kept because Prettier honors it in JS/TS
  - Not a function's parameters or return type: behind them it is for what follows, the return type or the body.
    Any one between a head and its body targets the body
- Placement and target are separate questions: a suppression line comment ending the `=` line (or a property's `:` line) keeps its line (printed right after the operator) and targets the right-hand side
- Statements, directives and class members: content verbatim, terminator per `semi`; a node without a terminator of its own prints its whole span.
  Prettier differs for some TS declarations (DIVERGENCES.md#suppressed-terminator-per-semi)
  - A pre-`export` decorator is inside the ignored range
  - A `for` head declaration has no terminator of its own and stays verbatim
- Expressions: verbatim with the comments inside, a cast target with its cast parens

### Comments and layout

`uniform-rule (comment presence never changes layout)` (FORMATTER_POLICY, reason (3)) is about which layout rule applies, not about identical output:

- A line comment rides a `line_suffix` and takes no width;
  an inline block comment takes width like any token, so it can change what fits
- Where Prettier lets a comment switch the rule and we follow it, the sites are a compat table (FORMATTER_POLICY "Comment placement")

Hugging (content glued to its opener, a union printed inline) is such a table.
A same-line block comment right before the hugged content, pinned in `tests/fixtures/ts/comments/hug-block-comment.ts`:

- stops the hug: a sole object or array argument, a last-argument arrow, a sole object-pattern parameter
- keeps the hug: an object type after a `:` (parameter, return type), a sole type argument, the right side of `=`
  - but a multiline one whose lines all start with a `*` breaks after the `=` or the `:`, as in Prettier

A JSX container does not hug a call with a comment before it, in the kept parens of its callee too (`{(/* c */ a || b).c(() => {})}`),
pinned in `tests/fixtures/js/comments/left-edge-paren-comment.js`.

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

### Decisions made at two places

One place decides, another prints accordingly, and few asserts catch a drift.
The rustdoc of the function named here says what has to agree: check its callers too, and pin the change in a fixture.

| Symptom                                                                                      | Start at                                                                                                 |
| -------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| A comment prints on the other side of a `(`, or the content of kept parens is indented twice | `paren_comments_start`, `paren_block_start`, `Comments::is_in_paren_block`                               |
| A comment in dropped parens changes the layout on one pass only                              | `right_edge_leaf_end` (right end), `left_edge_comments_start` and `expression_comments_start` (left end) |
| The blank lines around a deferred comment are miscounted                                     | `lines_after_skipping_terminators`                                                                       |
| A suppressed statement's `;` differs from a formatted one's                                  | `suppressed_statement_content_end`, `write_suppressed_statement`                                         |
| A suppressed node is formatted                                                               | `write_suppressed_expression`, `Comments::limit_comments_up_to`, `AssignmentLike::right_start`           |
| A suppressed import is sorted                                                                | `Comments::is_node_suppressed`                                                                           |
| A union prints from column 0, or its `=` is laid out for another shape                       | `union_prints_itself`, `alias_union_hugs`                                                                |
| The debug assertion of `TSUnionType::write` fires                                            | `leading_comments` in `print/union_type.rs`                                                              |
| A comment near no other one is dropped or misplaced                                          | `Comments::is_quiet`                                                                                     |

## Known issues

Meant to be fixed, deferred (FORMATTER_POLICY "Fixing").

### Comments

What a single comment between two tokens breaks is in `tests/comment_gaps.snap`: some of it prints invalid code.

#### Changes what the code or a comment means

- A type cast comment before the `(` of an `if` or a `while` becomes a cast where the test gets parens of its own (`if /** @type {T} */ (a = b)`)
- A comment between a type cast comment and its `(` (`/** @type {T} */ /* d */ (a)`) loses the cast
- A type cast comment on what is no cast becomes one in an argument list's gap (`a /** @type {T} */ (// c` + break + `b)`)
- A bundler annotation before a statement's `;` (`b() /* @__PURE__ */;`) prints behind the `;`, and leads the next statement on the second pass, not a fixpoint
  - With `semi: false`, a type cast comment there too (`a /** @type {T} */` + break + `;(b).c()`), where it was no cast
- The parens limiting a pure annotation (DIVERGENCES.md#pure-annotation-parens) are dropped where more parens are between it and its target
  (`(/* @__PURE__ */ (a())).b()`), and around what is no call, member or name (`(/* @__PURE__ */ import("x")).then()`)
- An annotation before the body of a label stays outside the parens added to what it is for (`label: /* @__PURE__ */ a() && b || c`)
- A suppression comment in the source parens around an expression, at uncommon places:
  - behind a binary or logical operator, ending its line (`a || // prettier-ignore` + break + `b  (  )`), it suppresses nothing, as in Prettier
  - around the first members or calls of a chain (`(// prettier-ignore` + break + `a.b(  c  )).d()`), it suppresses the head of the chain only, or nothing when that is in more parens
  - before a default value's or an assignment's `=` (`[a,b] // prettier-ignore` + break + `= c`), it moves behind the `=` and is for the value on the second pass
- A suppression covers more, or less, than written once parens or a `|` are gone (the text itself is stable):
  - in dropped parens at the left end, all that then starts there (`((/* prettier-ignore */ a   +b) && c) || d` covers `&& c`, `let a: (` + break + `// prettier-ignore` + break + `A<B,C>) & D` the intersection)
  - for a union's first member, the whole union once its `|` is dropped (`| /* prettier-ignore */ A<X,Y> | B<X,Y>`)
  - a block one behind a union's member that does not end the line covers nothing (`A<X,Y> /* prettier-ignore */ | B`, `has_trailing_suppression_comment`); Prettier honors it
- A suppression comment behind a `,` that ended its line targets the next element once the list fits on one line, not a fixpoint:
  `f(a  + 1, /* prettier-ignore */` + break + `b)` -> `f(a  + 1, /* prettier-ignore */ b)`
- A suppression comment ending the line of a JSX chain's `:` (`a ? <b /> : // prettier-ignore` + break + `<d   />`) targets the consequent
- A `-next-line` directive on one line with an annotation or a cast that goes inside added parens (`a ||` + break + `/* eslint-disable-next-line */ /* @__PURE__ */` + break + `b() && c`)
  loses its target: only the one behind it goes inside
- An own-line comment right after a kept union's `(` prints outside it (`keyof (` + break + `/* c */ X | null)` -> `keyof /* c */ (X | null)`; an array's element and an intersection's member too),
  so its next node changes (a `prettier-ignore` there would target `(X | null)`, not `X`; `outer_leading_comments_len`); Prettier keeps it inside, behind the first `|`.
  The hug decision follows that placement (`first_member_comment`), so a fix changes both

#### Not a fixpoint

The second pass is one, unless said otherwise.

- A line comment before the `;` of a body nested in a `do` (`do if (a) b() // c` + break + `; while (d)`) breaks after the `do` on the second pass only:
  `riding_line_comment` excludes a do-while's own body, not one nested in it
- A second comment behind the `;` of a do-while's body (`do b // c` + break + `; // d` + break + `while (e)`) is indented as the body on the first pass only
- Two comments around a member's `.` or `[` at an uncommon place:
  `a // c` + break + `?.b?./* d */[c](e);`, one before and one behind the `.` of `import("x").A`,
  or the `,` of a sequence (`for (a // c` + break + `, /* d */` + break + `b;;) {}`), which only changes its indent
- A blank line before a comment in an argument's dropped parens (`f(a, (` + blank line + `/* c */ b))`) breaks the arguments on the first pass only
- A comment in the dropped parens at the right edge of a kept pair (`(a + (b` + break + `/* c */` + break + `)).d`) breaks the pair on the first pass only,
  and a line comment there leaves the pair, with what is behind it (`(a + (b // c` + break + `) /* d */).e`)
- A suppression alone on its line in dropped parens a conditional's branch starts with (`a ? (` + break + `/* prettier-ignore */` + break + `b * c) + d : e`) gets its own line on the first pass only
- A line comment in the dropped parens a call under a unary operator starts with (`x = !((// c` + break + `a)())`) breaks after the `=` on the second pass only
- A line comment around a JSX attribute's `=` (`<a b= // c` + break + `"d" />`) moves behind the element, and past the parens added for it on a second pass
- A block comment on the line below a line comment that did not break the line (`import a, // c1` + break + `{ b /* c0 */, c } from "c"`, `A[ // c1`, `A & // c1`)
  waits behind it, moves behind the statement, and loses its indent on the second pass
- The right edge walk (`right_edge_leaf_end`) does not go into a TS `as` / `satisfies` type,
  so a line comment there settles only on the second pass (Prettier too):
  `y = a + (b as (T // c` + break + `));` breaks after `y =`
- Two comments at one place inside a type, at uncommon places: `let a /* c */ // d` + break + `: B`,
  a block comment before the `)` of a kept union that breaks (`(A // c` + break + `| B /* d */)[]`),
  in the brackets of an array type, which they leave (`A[/* c */ /* d */]`)
- An own-line comment before the `)` of a kept type at the end of a statement (`type A = B & (C | D` + break + `// c` + break + `);`), or behind a suppressed one, loses its indent on the second pass
- An own-line comment in the dropped parens at the left edge of a conditional type (`type A = (` + break + `// c` + break + `B) extends C ? D : E`)
  breaks the conditional on the first pass only, and one there in the added parens of an array's element (`((` + break + `// c` + break + `B | D) & C)[]`) stays glued to the `(`

#### Another side, break or indent than elsewhere, stable

- A block comment before the `)` of an expression kept in parens in a `for (;;)` slot or a `case` prints outside them (`for (;(x = y /* c */);)`)
- A comment between an import's or export's `}` and its `from` prints behind the `from` (`import { a } /* c */ from "a"` -> `import { a } from /* c */ "a"`),
  neither its source side nor Prettier's place (`{ a /* c */ }`). So does a line comment behind a default or a `* as a`, with another one behind the `from`
- What follows a comment ending its line is not indented, unlike elsewhere (DIVERGENCES.md#member-line-comment-indent):
  type arguments in a heritage clause (`implements B` + break + `/* c */` + break + `<C>`) or of an instantiation expression, the expression of a `<A>` assertion, a template behind a block comment (`foo /* c */` + break + `` `x` ``)
- A line break around a comment not kept, or added (FORMATTER_POLICY.md "Comment placement"):
  - a suppression line comment behind an `as` before a union leaves the operator's line
  - a block comment behind a line comment before a call's `(` breaks (`(a // c` + break + `) /* d */ (b)`), and several on a line before a closer get a line each
  - a suppressed `if` consequent followed by an `else` takes its own line, as in Prettier
- A comment that changes the layout or its side:
  - a line comment in the empty parameters of a last-argument function stops the hug, unlike in a first argument's (DIVERGENCES.md#first-argument-dangling-comment-hug)
  - a leading comment gives a `return` / `throw` assignment two pairs of parens (`return (` + break + `// c` + break + `(a = b)` + break + `);`)
  - a block comment before the `(` of a returned sequence, or between `?.` and an empty `()`, moves into the parens
  - a line comment behind a mapped type's `:` moves back into the `[...]`
  - a block comment after a `<T>` assertion joins the type
  - a block comment right behind the `(` of an arrow chain called at once (`(/* c */ (a) => (b) => c)()`) ends that line where the chain breaks
  - a block comment behind the `as` of a `* as a` keeps the break behind it, unlike behind any other keyword
  - a block comment in `import a = require(/* c */ "a")` breaks its parens
  - a comment before a call's `!` does not break the member chain, as the same comment without the `!` does
- Against the opener rule (FORMATTER_POLICY.md "Comment placement"), a line comment right behind an opener does not get its own line:
  - it moves out, as in Prettier: before the statement (`do a; while (// c` + break + `b)`), or behind it (`type A = B[// c` + break + `"c"]`)
  - it stays glued to the opener: `(// c` + break + `A | B)[]`, `keyof (// c` + break + `A | B)`, a template literal type's `${`

### Parentheses

- An identifier `await` at the end of a longer left operand (`(!await) as X`, `(a + await) in b`) gets no parens
  (DIVERGENCES.md#await-yield-identifier-parens): invalid code. The fix walks the right end of the operand, too much for code nobody writes

### Semicolons

- Not worth a fix (about 100 lines, and no real file of the corpus has one):
  with `semi: false`, a `;` the next line needs is left out, which is invalid code or changes its meaning (Prettier too), after:
  - a declaration without a body, before a `{ }`: it becomes the body
    (`declare function f(): number;` + break + `{ g(); }`, an overload, `declare module "a";`)
  - a `global;` statement in TS, before an identifier, a `{` or an `export`: it reads as a `declare global`
  - a `let;` statement, before a name: it reads as a declaration
  - a type ending in a JSDoc `?` (`let e: unknown?;`): a type error already
  - a type named `abstract`, before a `new` (`type A = abstract;` + break + `new B()`)

### Layout

- Prettier's output is not followed yet, found by its conformance fixtures:
  - `Boolean?.(a || b)` is laid out as `Boolean(a || b)`, which Prettier excludes on purpose (prettier/prettier#18087)
  - an instantiation expression has parens only where a binary operator needs them (`(make<T>) * y`, prettier/prettier#20351, prettier/prettier#20454)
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

### Comment gaps

See `tests/comment_gaps.rs`: add a template for a new syntax. A change only removes violations from its snapshot.
