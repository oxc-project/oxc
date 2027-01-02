# Coding agent guides for `crates/oxc_formatter_htmlish`

Follow @../oxc_formatter_core/FORMATTER_POLICY.md , this file holds only the htmlish-specific rules.
Known divergences live in DIVERGENCES.md.

## Overview

Formatter for HTML and the template languages built on it (Vue, Angular, ...), on `oxc_formatter_core`.

### Parser

Parses with [`oxc-htmlish-parser`](https://github.com/oxc-project/oxc-htmlish-parser).
Parse behavior and its own divergences are that repo's `AGENTS.md` / `DIVERGENCES.md`.

### Dialects

What a dialect changes in the shared rules is a `DialectRules` field (`src/rules.rs`), resolved once per document;
a dialect adds a field there, not a `Dialect` check at the use site.

The dialects share rules of behavior, not output shapes:

1. What the dialect's compiler reads is the input, and differs by dialect: which whitespace renders, what a `{}` is, which parts it rejects
   ("What the dialect's compiler makes of a part" below, "What Vue reads", "What Astro reads")
2. The rules of behavior apply to every dialect on that input: no whitespace that renders is added or dropped (but under `htmlWhitespaceSensitivity: "ignore"`),
   a hug breaks at its delimiters ("Interpolations"), a part no formatter stands behind prints as written, the print width decides where a line can break
3. An output shape is shared with another dialect (`uniform-rule (same construct, same output: HTML's …)`) only where both compilers read the construct alike
   (FORMATTER_POLICY.md (3)); where they read it otherwise, the dialect's own reading decides, then its Prettier plugin's output
4. The compiler is its latest stable release (the oracle, oxc-htmlish-parser's AGENTS.md), and the output reads as the input does
   in every older release the dialect still formats for, not in the oracle's only: no two tokens are glued into one that one of them reads otherwise.
   Angular's are its active and LTS releases ("What Angular reads"); Svelte formats for Svelte 5 only ("What Svelte reads"), Astro for Astro 7 only (`@astrojs/compiler-rs`);
   Vue names none, so its oracle alone decides

### Preprocess

The facts the printer needs besides the AST (CSS display, whitespace sensitivity, kept children, borrowed tag markers)
are a table keyed by `NodeId` (`src/tree/`).
The AST is never rewritten.

### Tags

An end tag the source omits is never added (DIVERGENCES.md#unclosed-at-end, DIVERGENCES.md#omitted-end-tag).
A normalization is applied only where it is known safe for every reader, as in `oxc_formatter_css` (its AGENTS.md "Case"):
a void element prints `/>`, a doctype `<!doctype html>` in a standalone HTML document (a Vue file read as HTML too), Angular template or Astro file only,
whose reader is an HTML parser (DIVERGENCES.md#doctype-case),
and the tag and attribute names Prettier knows print lowercase in a `.html` file and a Vue file read as HTML only (DIVERGENCES.md#tag-name-case).

The borrow rules (`src/print/tag.rs`) are shaped like Prettier's `print/tag.js` against the policy, kept deliberately (why: its module doc).

## Embedded languages

Content in another language goes to the session's dispatcher (`src/print/embed.rs`), and prints as written where it is not formatted:
`<script>` / `<style>` bodies, `style` / `on*` values, in Vue (`src/print/vue.rs`) `{{ }}`, directive values and the blocks that are no markup,
and in Angular (`src/print/angular/`) `{{ }}`, `[x]`, `[(x)]`, `(x)`, `*x`, `{{ }}` in another attribute's value, block parameters and `@let`.
Vue's JS is a part in the file's script language, named by `JsInVueTemplate`;
Angular's is TS, named by `JsInAngularTemplate`, read as the parser splits it (`AngularExpression`):
each piece of code is dispatched on its own (the code with its pipes, each statement of `(x)`, each expression of `*x` or a block's parameters),
Angular's own syntax around them (comment, `;`, microsyntax, block parameters) prints in `src/print/angular/`,
and the host tells JS what Angular reads of the code (`JsEmbeddedIn::template_expressions_only`, and `JsEmbeddedIn::pipes`:
a pipe goes to JS as `(a) | new (~"name")((x))`, which JS prints as Angular writes it).
The host translates either into JS's `JsRoot` and `JsEmbeddedIn`.
JS parses as an ES module where its reader runs it as one, as a line break after `await` and `<!--` read otherwise in a classic script:
a `<script>` `Tree::is_module_script` names (`JsAsModule`), Astro's frontmatter, and Svelte's and Astro's template code (`JsInSvelte`, `JsInAstroExpression`);
a classic `<script>`, an `on*` value, Vue's and Angular's template code keep the name's reading (`Unambiguous`, a script but for an `import` / `export`).
A module is strict, so `with`, a legacy octal and `yield` as a name fail to parse there, and print as written, as its reader rejects them.
An attribute's value is laid out by its language, in the layout its marker names (JS's `JsRoot`, CSS's `CssEmbeddedIn`):
this crate only quotes it (`write_quoted`: the `"` and a group; a `"` in the value is `&quot;`, by `dispatch_attribute_value`), and knows nothing of the language's syntax,
but Angular's own (laid out around the pieces of JS in `src/print/angular/`).
A `<script>` body's output gets one HTML fact back, which no source body holds: a `</script` it prints is escaped (`escape_script_end`).

`embeddedLanguageFormatting: off` keeps an embedded language as written, what the dialect's oracle leaves as written there;
the dialect's own syntax formats, a part of it another formatter lays out included (DIVERGENCES.md#class-srcset-embedded-off):

| Dialect | Embedded, as written under `off`                                           |
| ------- | -------------------------------------------------------------------------- |
| HTML    | `<script>` / `<style>` bodies, `style` / `on*` values, a front matter body |
| Vue     | HTML's, and the blocks that are no markup, `{{ }}` and directive values    |
| Angular | HTML's, and `{{ }}`, bindings, block parameters and `@let` values          |
| Astro   | `<script>` / `<style>` bodies, `style` / `on*` values                      |
| Svelte  | `<script>` / `<style>` bodies, `<script generics>` values                  |

A host asks the session (`FormatSession::formats_embedded_languages`), not whether a dispatcher is installed, which it is under `off` too.
Astro's frontmatter, `{}` and its `jsx` template are its own language, whose code is JS: they format under `off`, and only `astroSkipFrontmatter` leaves the frontmatter as written.
Svelte's code (a `{}`'s, a block's head, a pattern, a snippet's parameters, `{@const}`, a declaration tag) is its own syntax too, whose code is JS: it formats under `off`
(its `style` / `on*` values print as written in every mode, Svelte's to read: `DialectRules::formats_style_and_handler_values`).
The host marks such a request (`DispatchRequest::host_language`, `print/embed.rs`'s `dispatch_js`); JS failing to parse one fails the format, but the frontmatter, which prints as written (rule 2 below).

What the dialect's compiler makes of a part decides how it prints, in every dialect:

1. A part it accepts is laid out by its construct's rule: Astro's `{/* c */}`, which renders nothing, as JSX lays out an empty container
2. A part it rejects prints as written, its boundary this crate's (FORMATTER_POLICY.md "Error semantics"): `{{ a + }}`, `(click)="// c"`, Astro's frontmatter.
   What tells a rejection is the parser's reading (`None`: Angular's own grammar, what printing it as TS would read otherwise) and JS's parse error;
   a rejection neither tells (an Angular binding's `a = b`) formats, which changes nothing the compiler reads.
   The structure (an unclosed `{`, a tag) is the parser's error, which fails the format.
   Astro's `{}` (`{a +}`) fails the format, as Svelte's and MDX's do: its `}` is where JS's grammar ends the code, so where JS rejects the code, no reader can tell where it ends.
   Printed as written, a wrong guess passes once Astro reads a stray `}` as text (withastro/oxc#13): the rest of a misread (`{x.replace(/}/g, '')}` ended at the `/}`) would be laid out as text
3. A part it accepts that the part's formatter cannot stand behind prints as written (a comment JS has no place for)

## Interpolations

How a Vue / Angular `{{ }}`, an Astro `{}` and a Svelte `{}` among children lay out; each rule names its source, a Prettier output, an entry, or a named rule.

- An interpolation is a `{{ }}`, an Astro `{}` or a Svelte tag that renders (`{a}`, `{@html a}`, `{@render a()}`) among children, of any kind (an Astro `{}` of no code, a spread, one whose code starts with markup too);
  not a `{{ }}` in an attribute value (its code formats, its place is the value's), nor one under `v-pre` / `ngNonBindable`, which is text,
  nor an Angular ICU expression, printed as written (DIVERGENCES.md#angular-i18n-content-as-written) and placed as one word, where Prettier formats and hugs it.
  In Astro `jsx`, `{" "}` where the compiler keeps a whitespace text (not a component's slot) is that whitespace, as JS prints it (apps/oxfmt/DIVERGENCES.md#astro-jsx-space-expression).
  Its code formats unless printed as written: a Vue / Angular one its language rejects or a trailing line comment ends (apps/oxfmt/DIVERGENCES.md entries),
  Angular `i18n` content and ICU cases (DIVERGENCES.md#angular-i18n-content-as-written), an Astro `{}` of no code or of leading markup (rule 5 of "What Astro reads"),
  and one in a `pre` holding markup (in an Astro `{}` too: markup is content there), whose content prints as written (`should_preserve_content`).
- Each edge of a node is free (whitespace is there, or would render nothing), glued to a sibling, glued to its parent's tag, or glued to an Angular block marker
  (DIVERGENCES.md#angular-glued-block-markers); whether whitespace renders is the node's `leading_sensitive` / `trailing_sensitive`
  (the element's display by its name, `htmlWhitespaceSensitivity`, Astro's `compressHTML`, Svelte's trimming of a fragment's edges: `DialectRules::fragment_edges_trimmed`).
  A line break at an edge glued to the parent's tag goes in the tag's marker the child borrows (`<b⏎  >x`);
  where none can go in, it stays glued: an Astro `<>`'s content (it lends none), a Svelte block where whitespace renders at that edge (it borrows none).
- A hug is an element whose only child is an interpolation glued to both its tags (`Tree::hugged_child`), wherever htmlish lays the element out
  (in Astro `jsx`, only in `pre` / `textarea`: JS lays out the rest of the template, where nothing is glued to a tag).
  It is a choice, Prettier's for `{{ }}` (`shouldHugContent`), made for every interpolation in every dialect, not a consequence of whitespace:
  an interpolation glued to a sibling (`x{{ a }}`) cannot break around it either, and is no hug.
  - A, placement: a hug keeps its delimiters glued to its tags; its opening tag's `>` stays glued to them unless the opening tag breaks
    (when it does not fit up to the content's first break opportunity), and then its end tag's `>` takes a line of its own, as Prettier prints `{{ }}`,
    but where it lends that `>` (C) or in a `pre`, which keeps its end tag whole.
    Any other interpolation is placed as a word of text is (DIVERGENCES.md#interpolation-element-as-text), an Astro `{}` as any other (DIVERGENCES.md#astro-plugin-html-printer),
    but that a `{{ }}` lends its `}}` to an element glued after it (`{{ a⏎}}<i`), and an Astro or Svelte `{}` lends nothing.
  - B, code: a `{{ }}`'s code is laid out bare by its language, on the delimiters' line when it fits, else on lines of its own, in its own group
    (as Prettier prints it, but apps/oxfmt/DIVERGENCES.md#interpolation-in-broken-parent, #interpolation-own-group, #js-in-angular-root-chain-not-indented).
    An Astro `{}` of code or of leading markup in a hug does the same with no spaces (apps/oxfmt/DIVERGENCES.md#astro-hug-breaks-at-braces),
    but before a `}` that a text of its markup runs to, which Astro reads as that text's (`{<a/>text}` keeps `text}` glued);
    one of no code lays out as JSX's empty container and a spread as its `...` then its code, in a hug too;
    elsewhere its code lays out as a JSX container's, in every mode (rule 5 of "What Astro reads"), its code breaking before a word glued after it as JSX's does (`{a +⏎  b}W`).
    After `<pre>`'s line break kept as written (rule 1 of "What Astro reads"), the content lays out from the root, as that line starts there.
    A Svelte one in a hug does the same as Astro's, its marker's space the line break (`{@html⏎  a⏎}`), and elsewhere lays out as a JSX container's
    (apps/oxfmt/DIVERGENCES.md#svelte-expression-code-as-js).
  - C, the `>` a hug lends to what is glued after it: while the hug is flat, any element's separator; once it breaks, a line break goes there only where what follows,
    with what is glued to it, cannot start on the line (DIVERGENCES.md#hug-lent-closing-end). A hug that is a last child lends it to its parent's end tag, as any last child does.
- Prettier `main` hugs a `{{ }}` with glued text too (`<span>{{ x }}:</span>`, `<span>({{ x }})</span>`, prettier/prettier#20521, prettier/prettier#20710): followed once released.

## What Vue reads

The output compiles as the input does, a template that does not compile included: to the same values and side effects.
A handler's value is part of it: Vue reports a promise it rejects, and vue-tsc types it; a `;` decides whether the handler returns it (`$event => (…)` or `{…}`).
The oracle is `@vue/compiler-sfc`, which compiles every `.vue` file (`@vue/compiler-dom`'s Node build; oxc-htmlish-parser's `tasks/differential`, `probe.ts vue <source>`);
the browser build, which reads some code otherwise (`isFnExpression` is a regex there), is none: it compiles in-DOM templates, no `.vue` file.
vue-tsc (`@vue/language-core`) is one where it agrees with the compiler, and the compiler wins where it does not:
vue-tsc returns the value of a lone expression statement whose last token is no `;` (`foo(() => { a(); })` too, which the compiler reads as statements),
a `function` in parens included (which the compiler reads as the handler).

Vue reads a value by its AST, but for its text in these places (`@vue/compiler-core`, at the version `tasks/differential` pins), the only ones formatting can change what it reads by:

| Where       | What of the text                                       | Kept by                                                                                                                                                                                  |
| ----------- | ------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `{{ }}`     | the first `}}` ends it                                 | parens around an object (`oxc_formatter`'s AGENTS.md "js-in-xxx" names the known gap)                                                                                                    |
| `v-on`      | but for a function, a `;` anywhere makes it statements | the handler's `;` (`ProgramSemicolons::MarksStatements`), parens around a leading `function` / `{` (`reads_as_statements`); `oxc_formatter`'s AGENTS.md "js-in-xxx" names the known gaps |
| `v-for`     | split at `in` / `of` and the last commas               | the alias printed as the params Vue splits (`JsRoot::FunctionParams { parens_when_many }`), as written holding `in` / `of`                                                               |
| `:style`    | a leading `[`                                          | no rule: no formatting moves the first token                                                                                                                                             |
| every value | put in the render function as written                  | a line comment closed, a top-level sequence in no parens as written (`JsEmbeddedIn::inlines_code`)                                                                                       |
| every value | character references, decoded before the code is read  | as written when it holds one, a `{{ }}` one to a quote (apps/oxfmt/DIVERGENCES.md#character-reference-in-code-as-written)                                                                |

A Vue release reading more of the text adds a row here, and its rule.

- A part keeps what Vue reads by a print rule where one exists (a handler's `;`, parens, the value on its own lines before the quote), JS's through its markers ("js-in-xxx" in `oxc_formatter`'s AGENTS.md)
  - What Vue reads wins over the options: under `semi: false`, a `;` still joins a handler's statements, a guard for Vue as the ASI guard is for JS
- Where none does, or where the formatter cannot tell, it prints as written (`v-pre`, a top-level sequence in no parens, a line comment no line break closes)
- A divergence where Prettier's output compiles otherwise is `semantics`;
  one that shows only with a part's language formatted is an embedding divergence, `apps/oxfmt`'s (this crate's fixtures run no dispatcher)

## What Angular reads

The output parses to the input's template AST, its expressions and i18n messages included.
The oracle is the latest stable `@angular/compiler`'s `parseTemplate`, spans aside:
oxc-htmlish-parser's `tasks/differential` pins it (`probe.ts angular <source>`; its AGENTS.md "The one rule" names the version).
Its older releases ("Dialects" (4)) are the ones Angular still supports (active and LTS):
`- -a` prints `-(-a)`, never `--a`, which 22.2 reads as two negations and 22.3 as a decrement
(apps/oxfmt's `conformance/fixtures/js-in-angular/update-formatted.component.html`).
The formatter cannot see `preserveWhitespaces` (a component's, the app's, or `ngPreserveWhitespaces`), so a whitespace change must render the same under both:

- `false` (the default) drops a whitespace-only text: whitespace added in a text renders, where only whitespace-only text was it does not
- `true` keeps every text, as HTML does, which this crate's whitespace sensitivity already covers

Angular reads the AST, but for its text in these places, each kept as Vue's are (a print rule, as written where none):

| Where                              | What of the text                                                         | Kept by                                                                                                                                                                                                             |
| ---------------------------------- | ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `{{ }}`                            | the first `}}` outside a string ends it                                  | parens around an object (`oxc_formatter`'s AGENTS.md "js-in-xxx" names the known gap)                                                                                                                               |
| every expression                   | Angular's own grammar, not TS's                                          | only what JS reads the same (`JsEmbeddedIn::template_expressions_only`); a JS reserved word as written (apps/oxfmt/DIVERGENCES.md#js-in-angular-reserved-word-as-written), a block comment too (a regex to Angular) |
| every expression                   | character references, decoded before the code is read                    | as written when it holds one, a `{{ }}` one to a quote (apps/oxfmt/DIVERGENCES.md#character-reference-in-code-as-written)                                                                                           |
| `@let`                             | its `;` ends the value                                                   | the `;`, even under `semi: false`; a value ending in a comment as written (apps/oxfmt/DIVERGENCES.md#js-in-angular-let-comment-as-written)                                                                          |
| `@placeholder` / `@loading`        | the last parameter runs to the `)`, whitespace included: an invalid time | the `)` right after it (DIVERGENCES.md#angular-time-parameter-before-paren)                                                                                                                                         |
| around a block's markers           | whitespace                                                               | the markers glued where it renders and there is none (DIVERGENCES.md#angular-glued-block-markers)                                                                                                                   |
| a block name                       | `@else⏎if` is an unknown block                                           | as written, on its own line (DIVERGENCES.md#angular-block-name-with-line-break)                                                                                                                                     |
| a `//` comment in a start tag      | it runs to the line break, past the tag's `>`                            | a line break after it (DIVERGENCES.md#angular-start-tag-line-comment-end)                                                                                                                                           |
| i18n content, `i18n-x` values, ICU | the message ID hashes it as written                                      | as written (DIVERGENCES.md#angular-i18n-content-as-written)                                                                                                                                                         |

An Angular release reading more of the text adds a row here, and its rule.

## What Astro reads

Astro's markup is neither HTML nor JSX: it parses only as htmlish, and compiles to HTML.
`prettier-plugin-astro` (at `apps/oxfmt/package.json`'s pin) prints `jsx` by Prettier's JSX printer and `html` / `none` by Prettier's HTML printer, each its own way
(it normalizes a tag's form and a class list in every mode, and keeps a `{}` in `pre` as written in no other dialect):
this crate decides each part by one rule, in every mode but where the compiler reads the mode, checked in this order.

`compressHTML` decides how the compiler reads whitespace, and so the markup's layout (rule 3); the file is Astro's in every mode, `jsx` too:
the syntax it accepts, comments and their directives (`<!-- prettier-ignore -->`, `<!-- prettier-ignore-attribute -->`, `{/* prettier-ignore */}`),
the options (`astro.allowShorthand`) and the values' formatting are the same in every mode.
In `jsx`, what this crate decides that JSX cannot express is a hole it writes (`print/astro/jsx.rs`):
JS lays out the JSX it reads and knows of Astro only the host facts `JsInAstroExpression` names, so no Astro rule goes into `oxc_formatter`.

1. Semantics: the output compiles to the input's static HTML, under the file's `compressHTML`, and renders the same.
   The oracle is `@astrojs/compiler-rs`'s `transform` (`compact`: `"jsx"`, `true` for `html`, `false` for `none`);
   a plugin output that compiles otherwise is not followed (`semantics`), however the plugin prints it:
   no `<>` around several roots (a `Fragment` to Astro), a prop as written (a component's, a custom element's but its `class`: its compiler passes the string on),
   `is:raw` content as written, the line break HTML drops after `<pre>` before a `{}` as written (its compiler puts it in the HTML); in `jsx`, a component's text edges as written
2. The invariants (FORMATTER_POLICY.md "Known divergences" (2)), whatever the plugin prints
3. The whitespace between nodes, and so the markup's layout, by how `compressHTML` reads it, the one part that differs by mode:
   - `jsx` (the default) reads it as JSX does: JS lays out the template, the frontmatter aside, as one JSX element (`print/astro/jsx.rs`, `DialectRules::jsx_template`);
     what JSX cannot hold is a hole this crate formats first (that module's doc), and a component's direct text reaches it as written (withastro/compiler-rs#216),
     which JS keeps by the element's name (`JsxMarkup::reads_raw_text`). With no dispatcher (this crate's fixtures), the template prints as written: only JS lays it out.
     An element whose name JSX cannot read prints as written: laid out by HTML's printer, its line breaks would drop spaces that render (none is in the corpora, and the plugin fails on one)
     - Where its compiler reads otherwise than JSX (whose compilers read every element's text alike), so that JS's JSX layout alone would change what renders:
       - an element whose content is no markup (`pre`, `textarea`, `script`, `style`, `is:raw`) keeps its whitespace as written, as HTML does
         (`<pre>⏎  a⏎</pre>` renders both line breaks, where JSX drops them): a hole, its text as written
       - a component's direct text reaches its slot as written, line breaks included (`<Comp>⏎  a⏎</Comp>` passes `⏎  a⏎`, where `<span>⏎  a⏎</span>` renders `a`):
         `JsxMarkup::reads_raw_text`
       - a component's lone whitespace text passes no slot, where `{" "}` passes one (`{ default: () => " " }`), JSX's spelling of the same space:
         `{" "}` is read as whitespace only where the two render alike (apps/oxfmt/DIVERGENCES.md#astro-jsx-space-expression)
   - `html` / `none` read it as HTML does: this crate lays out the template, as a `DialectRules` field lists where the two differ
     (`lone_whitespace`, `empty_slot_counts_as_comment`)
   - Whitespace at a block's edge is free by its CSS display, as in every dialect, though an element whose children render nothing then matches `:empty`
     (`<div> <slot /> </div>`): the plugin keeps it around a slot and a comment only (DIVERGENCES.md#astro-empty-slot-whitespace)
4. A tag's form and an HTML element's attribute values as in every dialect, in every mode: a tag as written but a void element's `/>`,
   a class list collapsed (as written under `sortTailwindcss.preserveWhitespace`), `style`, `on*`, `srcset` and `allow` formatted (in `jsx` holes), a doctype as in an HTML document (DIVERGENCES.md#doctype-case);
   no text dropped, one before the frontmatter's fence included, which its compiler renders nothing of
5. A `{}`'s code, Astro's own language, laid out by JS as a JSX expression container's in every mode, in `pre` too:
   but one of code a hug holds, which breaks at its braces first ("Interpolations");
   one of no code as an empty one (`{/* c */}`), one of markup up to its `}` (`{<a/> && b}`, children to Astro) as that markup;
   markup in its code in parens as JSX's (`&& (⏎  <b>…</b>⏎)` when it breaks, `{list.map((x) => (⏎  <li>{x}</li>⏎))}` always): the parens are code, and render nothing (apps/oxfmt/DIVERGENCES.md#astro-expression-markup-in-parens);
   a sequence in parens where its compiler reads it as one value (a child's, a prop's: `{(a, b)}`),
   as written where it puts the code in a call's arguments (an HTML element's value, a spread's: apps/oxfmt/DIVERGENCES.md#astro-sequence-in-call-arguments-as-written).
   Why JSX's and in every mode: a `{}` is the syntax of JSX's `{}` (its delimiters, its code TSX), not of Vue's `{{ }}`, and its compiler reads it alike in every mode,
   so it lays out alike in every mode (switching `compressHTML` reflows no code but around a markup whose layout changes), as `prettier-plugin-astro` lays it out but for the parens around its markup; the layouts render alike, so nothing else decides.
   Vue's and Angular's `{{ }}` keep Prettier's layout, for which JSX is no sibling (FORMATTER_POLICY: a sibling is measured per language).
   A hug is the one place JSX's rule cannot apply as JSX does, which puts a container on lines of its own where no whitespace can go: there it breaks at its delimiters as every hug does
6. Where none of these decides, the plugin's layout of the file's mode; one not matched is `cost`, its entry naming what matching would require

## What Svelte reads

Svelte 5's compiler, the version formatted (Svelte 4, whose compiler keeps the whitespace at an element's edges, is not):

1. No whitespace at a fragment's edges renders: an element's content, a component's, a block's (`clean_nodes`)
   (`DialectRules::fragment_edges_trimmed`, `Facts::keeps_fragment_edges`).
   An edge is one where only what the compiler takes out of the fragment lies past it (a comment, `{@const}`, `<svelte:head>`, a snippet, a root `<script>` / `<style>`);
   a hidden element or an empty block stays in the fragment: the whitespace between it and the edge goes, the whitespace past it renders as the content around it says
   (`<span> {#if b}{/if} x</span>` trims the first space, not the second).
   A block renders one of its branches or none, so the whitespace next to it renders where it would next to any branch, or past the block where it can render none
   (an `{#if}` or `{#each}` with no `{:else}`, an `{#await}` missing a branch): `<span>a</span>{#if c}<p>x</p>{/if}<span>b</span>` keeps its edges glued.
   The root is a fragment too, in every mode: it renders wherever the component goes, so its edges trim no more than another fragment's (`DialectRules::root_is_fragment`).
2. Inside `pre` / `textarea` and in a file under `<svelte:options preserveWhitespace />` (not `={false}`), the compiler keeps a fragment's edges,
   whose whitespace then renders as HTML's does, by `htmlWhitespaceSensitivity`: under `"css"` by the element's display, as in HTML and Astro's `none`
   (`<div> a </div>` is `<div>a</div>`, `<span> a </span>` keeps its spaces; whitespace at a block element's edge is free in every dialect).
   Whether the compiler keeps whitespace and whether it renders are two questions: this option answers the first, `htmlWhitespaceSensitivity` the second.
   `"strict"` reads every element's edges as an inline element's, which keeps them all, and so stands in for the build's `compilerOptions.preserveWhitespace`, which is not in the file.
   The line break HTML drops after `<pre>` renders where the client sets it as a text's value: in the text a `{}` joins (`<pre>⏎a {x}` sets `⏎a ${x}`),
   so there it is content, written or not, once the client renders it (`Builder::keeps_first_lf`; the server's HTML alone drops it, which as written keeps too).
3. The root's `<svelte:options>`, `<script>`s and `<style>` are no part of the markup's flow, as the compiler reads them apart:
   under `svelteSortOrder`, they are taken out before the root's flow is built (`tree/build/svelte.rs`), and the markup left reads as one flow:
   its texts around a part join, the whitespace around the parts one gap (DIVERGENCES.md#svelte-sort-order-gap-kept).
4. Which whitespace the compiler keeps is checked against its server output (`compile(source, { generate: "server" })`) for the input and the output,
   which shows it in the markup's text, and against its client output (`generate: "client"`) where the server's HTML leaves it to the browser's parser (the line break after `<pre>`);
   whether a kept whitespace renders is CSS's, as rule 2 says.

## Verification

```sh
cargo run -p oxc_formatter_htmlish --example htmlish_formatter [filename]
DUMP_IR=1 cargo run -p oxc_formatter_htmlish --example htmlish_formatter [filename]

# The oracle. The parser follows the file name as the example's variant does (`*.component.html` is angular).
node apps/oxfmt/node_modules/prettier/bin/prettier.cjs [filename]
```
