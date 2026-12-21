# Known divergences

Admission reasons and rules: see `crates/oxc_formatter_core/FORMATTER_POLICY.md` "Known divergences".

## whitespace-only-pre

- Why: semantics (whitespace in `pre` / `textarea` is content)
- Pin: `tests/fixtures/html/whitespace-only-pre.html`

```html
<!-- input -->
<pre> </pre>
<textarea>  </textarea>

<!-- ours -->
<pre> </pre>
<textarea>  </textarea>

<!-- prettier -->
<pre></pre>
<textarea> </textarea>
```

A whitespace-only `<pre>` or `<textarea>` keeps its content.
Prettier drops a lone whitespace-only text in `pre` (as in every element) and collapses one in `textarea` to a single space,
which changes what `pre` renders and what `textarea` submits.

## comment-only-element-edges

- Why: semantics (an element of comments only and no whitespace matches `:empty`)
- Pin: `tests/fixtures/html/comment-only-element-edges.html`
- Conformance:
  - `externals/plugin-astro/other/slot-empty-container-html/input.astro`
  - `externals/plugin-astro/other/slot-empty-container/input.astro`

```html
<!-- input -->
<div id="app"><!-- the client renders the app here, replacing this placeholder comment --></div>

<!-- ours -->
<div id="app"
  ><!-- the client renders the app here, replacing this placeholder comment --></div
>

<!-- prettier -->
<div id="app">
  <!-- the client renders the app here, replacing this placeholder comment -->
</div>
```

An element holding only comments and no whitespace gets no line breaks at its edges, as under `htmlWhitespaceSensitivity: strict` (`ignore` aside).
Nor does it break its children where Prettier puts its items on lines of their own (`ul`, `select`, `table`, `body`): it has no items, and the breaks would go into its tags (`<ul⏎  ><!-- c --></ul⏎>`).
`:empty` skips comments but not whitespace: Prettier's line breaks stop it matching (`#app:empty::before` showing a loading state).
An element with whitespace in it formats as in Prettier, even where dropping that whitespace makes it match `:empty` (`<div> <!-- c --> </div>`, `<div> </div>`):
the rule keeps an empty element as written, not whitespace. A `template` always matches `:empty` (its content is no child of it), so the rule skips it.
It applies in every dialect, one template one layout, though Vue's and (by default) Angular's and Svelte's compilers drop that whitespace themselves.
In Astro's `compressHTML: "html"` and `"none"`, an empty `<slot />` counts as a comment, rendering nothing when no content fills it (`<div class="footer"><slot name="footer" /></div>`);
in `"jsx"`, JS lays out the template, and its compiler drops the line breaks printed there.

## astro-dropped-whitespace-only-child

- Why: uniform-rule (whitespace the compiler drops prints as none, as an HTML element's lone whitespace under `astro.compressHTML: "html"`, which `prettier-plugin-astro` drops too)
- Pin: `tests/fixtures/astro/compress-html/whitespace.astro`
- Conformance:
  - `externals/plugin-astro/basic/html-custom-elements/input.astro`
  - `externals/plugin-astro/options/option-astro-compress-html-html/input.astro`
  - `externals/plugin-astro/options/option-astro-compress-html-none/input.astro`
  - `externals/plugin-astro/other/slot-empty-container-html/input.astro`
  - `externals/plugin-astro/other/slot-empty-container/input.astro`
  - `externals/plugin-astro/other/slots/input.astro`

```astro
<!-- input, `astro.compressHTML: "html"` -->
<p>a<slot> </slot><my-el> </my-el><Comp> </Comp></p>

<!-- ours -->
<p>a<slot></slot><my-el></my-el><Comp></Comp></p>

<!-- prettier -->
<p>a<slot> </slot><my-el> </my-el><Comp /></p>
```

The mode decides which whitespace Astro's compiler keeps; what it drops renders nothing, and prints as none:
an element's only child, a whitespace-only text, under `"html"` (a slot's fallback, a custom element's children too),
and a component's in every mode (`<Card> </Card>` passes it no slot), but a custom element's (`<my-el>`), which keeps it as an HTML element does under `"jsx"` and `"none"`;
under `"jsx"`, whitespace with a line break renders nothing either (`<slot>⏎</slot>` prints `<slot></slot>`, which the plugin prints `<slot> </slot>`, a space its fallback).
Svelte prints the whitespace its compiler trims at a fragment's edge as none by the same rule (`DialectRules::fragment_edges_trimmed`).
`prettier-plugin-astro` drops it in an HTML element only. The tag keeps its form (DIVERGENCES.md#astro-tag-form-as-written).

## astro-empty-slot-whitespace

- Why: uniform-rule (whitespace at a block's edge is free by its CSS display, in every mode and dialect)
- Pin: `tests/fixtures/astro/compress-html/whitespace.astro`
- Conformance:
  - `externals/plugin-astro/other/slot-empty-container-html/input.astro`
  - `externals/plugin-astro/other/slot-empty-container-jsx/input.astro`
  - `externals/plugin-astro/other/slot-empty-container/input.astro`

```astro
<!-- input, `astro.compressHTML: "html"` -->
<div class="footer"> <slot name="footer" /> </div>

<!-- ours -->
<div class="footer"><slot name="footer" /></div>

<!-- prettier -->
<div class="footer"> <slot name="footer" /> </div>
```

Whitespace at a block's edge is free by its CSS display, in every Astro mode as in every dialect: the mode decides which whitespace the compiler keeps, the display whether it renders.
Prettier drops it around a comment or a `<slot>` in a `.html` file too (`<div> <!-- c --> </div>` prints `<div><!-- c --></div>`).
Dropping it may make an element match `:empty` once its slot is empty, as Prettier's `.html` output does; DIVERGENCES.md#comment-only-element-edges keeps no whitespace, only an empty element.
`prettier-plugin-astro` keeps it around an empty slot and a comment, which render nothing (its `canRenderEmpty`),
but not around an expression or a component, which may render nothing too (`<div> {x} </div>` prints `<div>{x}</div>`):
the element matches `:empty` then, in both outputs alike, and keeping the whitespace around every child that may render nothing would leave no block edge free.
`"jsx"` is alike, where the plugin writes the spaces as `{" "}` on lines of their own.

## astro-tag-form-as-written

- Why: uniform-rule (a tag prints in the form written, in every mode and dialect)
- Pin: `tests/fixtures/astro/compress-html/tag-form.astro`
- Conformance:
  - `externals/plugin-astro/other/directive/input.astro`
  - `externals/plugin-astro/other/preserve-tag-case/input.astro`

```astro
<!-- input, `astro.compressHTML: "html"` -->
<Comp></Comp>
<slot></slot>
<h1 set:html={c}></h1>
<Astro.self></Astro.self>

<!-- ours -->
<Comp></Comp>
<slot></slot>
<h1 set:html={c}></h1>
<Astro.self></Astro.self>

<!-- prettier -->
<Comp />
<slot />
<h1 set:html={c} />
<Astro.self></Astro.self>
```

A tag prints in the form written, in every mode as in every dialect, a void element's `/>` the one normalization (`<br>` prints `<br />`).
`prettier-plugin-astro` self-closes an element of no content where its compiler renders the same (a component, a slot, one with `set:html` / `set:text`), in every mode,
but not a component whose name holds `.` (`<Astro.self></Astro.self>`, `<Card.Header></Card.Header>`), which renders alike either way too.
Prettier's JSX and HTML printers keep the form as written, the layouts of `"jsx"` and of `"html"` / `"none"` (an empty element of a `.vue` or `.html` file too). A file the plugin formatted keeps its form.

## astro-class-on-one-line

- Why: uniform-rule (an attribute value formats by the language it holds, in every mode and dialect)
- Pin: `tests/fixtures/astro/compress-html/class.astro`
- Conformance:
  - `externals/plugin-astro/basic/html-class-attribute-with-line-breaks/input.astro`

```astro
<!-- input, `astro.compressHTML: "html"` -->
<div class="  a   b
		c  "></div>

<!-- ours -->
<div class="a b c"></div>

<!-- prettier -->
<div
  class="a b
		c"
></div>
```

A class list prints its names one space apart, in every mode as in every dialect and as Prettier prints a `.html` or `.vue` file's (DIVERGENCES.md#class-ascii-whitespace, apps/oxfmt/DIVERGENCES.md#astro-jsx-attribute-values-formatted).
`prettier-plugin-astro` joins each line's names and keeps the line breaks, in every mode. HTML reads both lists alike.
Under `sortTailwindcss.preserveWhitespace` the list keeps its whitespace as written (apps/oxfmt/DIVERGENCES.md#tailwind-preserve-whitespace-class).

## astro-expression-comment-prettier-ignore

- Why: invariant (withastro/prettier-plugin-astro#507)
- Pin: `tests/fixtures/astro/prettier-ignore-expression.astro`

```astro
<!-- input, `astro.compressHTML: "html"` -->
<p>
  text before
  {/* prettier-ignore */}
  <a   href="/x"  >link</a>. text after
</p>

<!-- ours -->
<p>
  text before
  {/* prettier-ignore */}
  <a   href="/x"  >link</a>. text after
</p>

<!-- prettier -->
<p>
  text before
  {/* prettier-ignore */}
  <a   href="/x"  >link</a>>. text after
</p>
```

A `{}` of a `prettier-ignore` comment only, Astro's JSX form of `<!-- prettier-ignore -->`, suppresses the next node as that does, in every mode.
Under `"html"` and `"none"`, `prettier-plugin-astro`'s output is not a fixpoint: the ignored element's `>` prints again after it on every run.

## astro-caption-expression-spaces

- Why: semantics (Astro's compiler keeps the spaces between a caption's text and its expressions; withastro/prettier-plugin-astro#505)
- Pin: `tests/fixtures/astro/compress-html/caption.astro`

```astro
<!-- input, `astro.compressHTML: "html"` -->
<table>
  <caption>Compare {a} or {b} today</caption>
</table>

<!-- ours -->
<table>
  <caption>
    Compare
    {a}
    or
    {b}
    today
  </caption>
</table>

<!-- prettier -->
<table>
  <caption>
    Compare{a}or{b}today
  </caption>
</table>
```

A `<caption>` lays out as Prettier's HTML printer lays it out in a `.html` file, its children one per line, the spaces between them line breaks (DIVERGENCES.md#astro-plugin-html-printer).
`prettier-plugin-astro` drops the spaces around an expression there, in every mode: the caption reads "CompareAorBtoday".

## astro-plugin-html-printer

- Why: uniform-rule (markup lays out in its mode's language: HTML's under `astro.compressHTML: "html"` / `"none"`, as Prettier prints a `.html` file; a `{}` as any dialect's interpolation, Vue's and Angular's `{{ }}`, Svelte's `{}`)
- Pin: `tests/fixtures/astro/compress-html/html-printer.astro`
- Conformance:
  - `externals/astro-starlight/src/components/AnchorHeading.astro`
  - `externals/astrowind/pages/homes/mobile-app.astro`
  - `externals/astrowind/pages/homes/personal.astro`
  - `externals/astrowind/pages/homes/saas.astro`
  - `externals/astrowind/pages/index.astro`
  - `externals/fulldev-ui/components/ui/textarea/textarea.astro`
  - `externals/plugin-astro/basic/inline-whitespace/input.astro`
  - `externals/plugin-astro/options/option-astro-allow-shorthand-false/input.astro`
  - `externals/plugin-astro/options/option-html-whitespace-sensitivity-css/input.astro`
  - `externals/plugin-astro/options/option-html-whitespace-sensitivity-ignore/input.astro`
  - `externals/plugin-astro/options/option-html-whitespace-sensitivity-strict/input.astro`
  - `externals/plugin-astro/other/binary-expression/input.astro`
  - `externals/plugin-astro/other/clean-self-closing/input.astro`
  - `externals/plugin-astro/other/format-with-cursor-position/input.astro`

```astro
<!-- input, `astro.compressHTML: "html"` -->
<p>a: <br /> b</p>
<h1>
{x}</h1>
<textarea>
</textarea>

<!-- ours -->
<p>
  a: <br />
  b
</p>
<h1>
  {x}
</h1>
<textarea></textarea>

<!-- prettier -->
<p>a: <br /> b</p>
<h1>{x}</h1>
<textarea>
</textarea>
```

In `astro.compressHTML: "html"` and `"none"`, the markup lays out as HTML (AGENTS.md "What Astro reads" rule 3), which this crate prints as for a `.html` file.
`prettier-plugin-astro` lays it out by a printer of its own, older than Prettier's HTML printer:
a line break after a `<br />` that whitespace follows, one before a lone child after a line break (an element, or a `{}`, which ours places as any interpolation), line breaks kept between inline siblings,
an end tag's `>` borrowed onto the next line after an inline child glued to its end (`c.</span⏎>`), an element of comments only glued to them (DIVERGENCES.md#comment-only-element-edges),
a self-closing element's attributes kept on one line past the width, its `/>` moved to the next line (`<svg … ⏎/>`, where ours breaks the attributes),
the content of `title`, `iframe`, `noembed`, `noframes` and `math` as written (the plugin's raw text elements, which Prettier's HTML printer and ours lay out, in every mode),
and no line break after `<textarea>`, which HTML drops (in every mode: in `jsx` a `<textarea>` is a hole this crate prints).
The plugin's printer also lends an inline element's `>` to a glued text in one place and not in another of the same form.
A `{}` right after `<pre>`'s dropped line break keeps it as written, which its compiler puts in the HTML (htmlish's AGENTS.md "What Astro reads", rule 1).

## astro-component-prop-as-written

- Why: semantics
- Pin: `tests/fixtures/astro/compress-html/props.astro`, `tests/fixtures/astro/prop-quotes.astro`

```astro
<!-- input -->
<Card class="  a   b
  c  " a="&quot;x&quot;" style="color:red" />

<!-- ours -->
<Card
  class="  a   b
  c  "
  a="&quot;x&quot;"
  style="color:red"
/>

<!-- prettier -->
<Card
  class="a b
  c"
  a='"x"'
  style="color:red"
/>
```

A component's or a custom element's attribute is a prop, whose string Astro's compiler reads as JS's: its escapes, but no character reference
(`{ "class": "  a   b\n  c  " }`, `a="&quot;"` passes `&quot;`), unlike an HTML value (and a Vue prop), whose references are its encoding.
Its value prints as written in every mode, only its quote the mode's (HTML's rule in `html` / `none`, JSX's in `jsx`), which the value holds none of, as written where it holds both.
`prettier-plugin-astro` changes the value: it collapses a prop's class list as an HTML element's, and reads `&quot;` and `&apos;` as quotes.
Under `sortTailwindcss`, its Tailwind classes sort as JSX's do, the classes kept, their order and whitespace the sorter's (`preserveWhitespace`), except in one holding a `\`, an escape the sort could move.
A custom element's `class` collapses as an element's (DIVERGENCES.md#class-ascii-whitespace), but where it holds a `\` (`a\⏎b` continues the string):
Astro's runtime writes a custom element's props as its attributes, and a renderer passes `class` to its host's, so its class names reach the DOM's `class`.
Only `class`: its whitespace separates names wherever it goes, where a `style` or `on*` value, a JS string to the element, is no CSS or JS to format.

## astro-text-before-frontmatter

- Why: uniform-rule (a formatter drops no text: text after `</html>` in a `.html` file, which Prettier keeps, and a `---` front matter in a Svelte file, which its compiler reads as text)
- Pin: `tests/fixtures/astro/basic.astro`

```astro
<!-- input -->
before the fence
---
const a = 1
---
<p>{a}</p>

<!-- ours -->
before the fence
---
const a = 1;
---

<p>{a}</p>

<!-- prettier -->
---
const a = 1;
---

<p>{a}</p>
```

A text before the frontmatter's fence prints before it: Astro's compiler renders nothing of it, but a formatter drops no text, in every dialect.
`prettier-plugin-astro` drops it.

## cj-whitespace

- Why: semantics (Firefox drops a line break between two Chinese / Japanese characters, which other browsers render as a space)
- Pin: `tests/fixtures/html/cj-whitespace.html`

```html
<!-- input, printWidth 80 -->
<div lang="zh-Hant-TW">
  這個段落是那麼長，
在一行寫不行。最好
用三行寫。
</div>
<p>漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字</p>

<!-- ours -->
<div lang="zh-Hant-TW">
  這個段落是那麼長，
  在一行寫不行。最好
  用三行寫。
</div>
<p>
  漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字
</p>

<!-- prettier -->
<div lang="zh-Hant-TW">這個段落是那麼長， 在一行寫不行。最好 用三行寫。</div>
<p>
  漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字 漢字
  漢字 漢字 漢字 漢字 漢字
</p>
```

In a text, whitespace between two Chinese / Japanese characters (letters or CJK punctuation) keeps its kind:
a line break stays one, and a space never becomes one.
Firefox 159 drops such a line break and Chrome 138 renders a space (CSS Text 3 leaves it to the browser), so either change renders differently in one of them.
Next to one only (Latin, Korean, an element's edge), every browser renders a line break as a space, and the text wraps as usual.
Markdown keeps it the same way (crates/oxc_formatter_markdown/DIVERGENCES.md#cj-line-break).

## doctype-case

- Why: uniform-rule (same construct, same output: the doctype of a `.html` file, which Prettier lowercases)
- Pin: `tests/fixtures/html/doctype-case.hta`, `tests/fixtures/vue/doctype-in-vue.vue`
- Conformance:
  - `externals/plugin-astro/other/doctype-with-extra-attributes/input.astro`

```html
<!-- input (an .hta file) -->
<!DOCTYPE html>
<html><body><p>a</p></body></html>

<!-- ours -->
<!doctype html>
<html>
  <body>
    <p>a</p>
  </body>
</html>

<!-- prettier -->
<!DOCTYPE html>
<html>
  <body>
    <p>a</p>
  </body>
</html>
```

`<!DOCTYPE html>` prints `<!doctype html>` in a standalone HTML document, whose reader is an HTML parser
(`.hta` / `.inc` files in oxfmt too, and a Vue file read as HTML, as its names: DIVERGENCES.md#tag-name-case), an Angular template (a `.html` file to Prettier), and an Astro file, which compiles to HTML.
A doctype with an identifier (`<!DOCTYPE html PUBLIC …>`) keeps its `DOCTYPE` as written, as in a `.html` file to Prettier, though `prettier-plugin-astro` lowercases it.
Prettier lowercases it in a file named `.html` / `.htm` only, as it decides by file name.
Elsewhere (XHTML, a Vue single-file component, an embedded part) it prints as written, as in Prettier (but apps/oxfmt/DIVERGENCES.md#doctype-case-in-script).
The `html` in any doctype prints lowercase (`<!DOCTYPE html PUBLIC …>`), as in Prettier.

## doctype-html-in-one-pass

- Why: invariant
- Pin: `tests/fixtures/html/doctype-html-in-one-pass.html`

```html
<!-- input -->
<!DOCTYPE HTML>

<!-- ours, and Prettier's second pass -->
<!doctype html>

<!-- prettier -->
<!DOCTYPE html>
```

Prettier's output is not a fixpoint: it lowercases the `HTML` and the `<!DOCTYPE` in different passes.
`<!DOCTYPE HTML>` prints `<!doctype html>` in one.

## class-ascii-whitespace

- Why: semantics (class names are separated by ASCII whitespace only)
- Pin: `tests/fixtures/html/class-ascii-whitespace.html`

```html
<!-- input (the space in `a b` is U+00A0) -->
<div class="a b  c"></div>

<!-- ours -->
<div class="a b c"></div>

<!-- prettier: `a` and `b` are now two classes -->
<div class="a b c"></div>
```

A class list collapses and trims ASCII whitespace; a no-break space stays part of a class name.
Prettier collapses and trims with JavaScript's `\s`, which splits `a b` written with a literal U+00A0 (one class) into two classes.

## end-tag-indentation-as-printed

- Why: uniform-rule (same construct, same output: Prettier's output for the same layout indented with spaces; prettier/prettier#17048)
- Pin: `tests/fixtures/html/end-tag-indentation-as-printed.html`, `tests/fixtures/html/use-tabs/end-tag-indentation-as-printed.html`

```html
<!-- input (useTabs) -->
<div>
	<div>
		<!--
		comment
		-->
	</div>
</div>

<!-- ours -->
<div>
	<div>
		<!--
		comment
		-->
	</div>
</div>

<!-- prettier -->
<div>
	<div>
		<!--
		comment
		--></div>
</div>
```

When the last child is a comment or `pre` text ending in a line break plus the element's indentation, the end tag follows it on the same line.
That indentation is counted in the printer's indent unit: a tab per level with `useTabs`, `indentWidth` spaces otherwise.
Prettier counts `tabWidth` × depth characters, tabs or spaces alike.
With `useTabs`, a comment closing one level deeper than its element then counts as being at the element's indentation and the end tag joins it,
while the same layout written with spaces keeps the end tag on its own line.
Without `useTabs`, a tab-indented tail of that many characters joins likewise.

## srcset-zero-density

- Why: semantics (`0x` is a density the HTML srcset parser accepts; without it the candidate defaults to `1x`)
- Pin: `tests/fixtures/html/srcset-zero-density.html`

```html
<!-- input -->
<img srcset="a.png 0x, b.png 2x">

<!-- ours -->
<img srcset="a.png 0x, b.png 2x" />

<!-- prettier -->
<img srcset="a.png, b.png 2x" />
```

A `0x` (or `-0x`) descriptor is kept, printed as `0x`.
Authors must write a density above zero, but the HTML srcset parser reads `0x` as density 0 (infinite natural dimensions), not as the default `1x`.
Prettier's srcset parser treats a zero density as absent and drops it.

## class-srcset-embedded-off

- Why: uniform-rule (`embeddedLanguageFormatting` governs embedded languages only)
- Pin: `tests/fixtures/html/class-srcset-embedded-off.html`

```html
<!-- input (embeddedLanguageFormatting: off) -->
<div class="  a   b  "></div>
<img srcset="a.png 1x,b.png   2x">

<!-- ours -->
<div class="a b"></div>
<img srcset="a.png 1x, b.png 2x" />

<!-- prettier -->
<div class="  a   b  "></div>
<img srcset="a.png 1x,b.png   2x" />
```

`class` and `srcset` values are HTML's own syntax, so they format under `embeddedLanguageFormatting: off` too.
Only embedded languages stay as written: `<script>` / `<style>` bodies, `style` / `on*` attributes and a front matter body.
Prettier prints `class` and `srcset` in its embed step, which `off` skips together with the embedded languages.

## verbatim-embedded-body

- Why: semantics (a body's lines are its code's: indenting them changes a multi-line string's value)
- Pin: `tests/fixtures/html/verbatim-embedded-body.html`
- Conformance:
  - `externals/prettier/html/js/something-else.html`
  - `externals/prettier/html/multiparser/unknown/unknown-lang.html`
  - `externals/prettier/html/script/script.html`
  - `externals/prettier/html/svg/embeded/svg.html`
  - `externals/prettier/html/svg/embeded/svg.svg`
  - `externals/prettier/html/whitespace/snippet: *` (`U+2005` should indent like `U+005F`, its body indented with a U+2005)
  - `externals/prettier/misc/embedded-language-formatting/in-html/test.html`
  - `externals/prettier/vue/multiparser/unknown/unknown.vue`
  - `externals/prettier/vue/vue/interpolations.vue`
  - `externals/plugin-astro/styles/format-nested-style-tag-content/input.astro`
  - `externals/plugin-svelte-printer/script-lang-typescript.svelte`
  - `externals/plugin-svelte-printer/script-type-typescript.svelte`
  - `externals/plugin-svelte-printer/typescript-call-generic-function.svelte`
  - `externals/plugin-svelte-printer/typescript-without-lang-attr.svelte`

```html
<!-- input (a body that does not format: `embeddedLanguageFormatting: off`, an unknown type, a parse failure) -->
<div>
  <script type="text/x-unknown">
    const s = `a
b`
  </script>
</div>

<!-- ours -->
<div>
  <script type="text/x-unknown">
    const s = `a
b`
  </script>
</div>

<!-- prettier -->
<div>
  <script type="text/x-unknown">
    const s = `a
    b`
  </script>
</div>
```

A `<script>` / `<style>` body that does not format prints as written with its element, its lines and the whitespace at its edges included:
the formatter cannot tell a line inside a string or a template literal from one between statements.
Prettier dedents the body and indents it as the element's children, which writes spaces into the value of `` `a⏎b` ``.
A Svelte root `<script>` reads in the component's language, TS only under `lang="ts"` as its compiler reads it (`content_language`):
TS under no `lang`, `lang="typescript"` or `type="text/typescript"` does not parse, where `prettier-plugin-svelte` formats it as TS.

## script-display-none

- Why: semantics (whitespace added on both sides of a `script` renders between its inline neighbors)
- Pin: `tests/fixtures/html/script-display-none.html`
- Conformance:
  - `externals/prettier/html/tags/tags.html`

```html
<!-- input -->
<p><span>a</span><script src="a.js"></script><span>b</span></p>

<!-- ours -->
<p>
  <span>a</span
  ><script src="a.js"></script
  ><span>b</span>
</p>

<!-- prettier -->
<p>
  <span>a</span>
  <script src="a.js"></script>
  <span>b</span>
</p>
```

```html
<!-- input -->
<div>Price: <span>10</span> <meta itemprop="priceCurrency" content="USD">USD, and some more text that wraps the line</div>

<!-- ours -->
<div>
  Price: <span>10</span> <meta itemprop="priceCurrency" content="USD" /> USD,
  and some more text that wraps the line
</div>

<!-- prettier -->
<div>
  Price: <span>10</span> <meta itemprop="priceCurrency" content="USD" />USD, and
  some more text that wraps the line
</div>
```

An element with the UA stylesheet's `display: none` (`script`, `style`, `link`, `meta`, `title`, ...) renders nothing:
the whitespace on both its sides is one run between the content around it, judged as if the element were not there.
- Between inline content, a run without whitespace stays glued (`>` borrowed);
  one with whitespace may break at any of its gaps, as it renders one space either way.
- Next to a block or a parent's edge the run renders nothing and breaks freely,
  though a gap between two non-blocks stays on the line where it fits (`<p>x<meta /></p>`).

Prettier lays `script` out as a block and puts it on its own line, which turns `a` and `b` glued around it into `a b`:
it did so for glued scripts between blocks (`</script><script>` borrowing `>`, prettier/prettier#6393, prettier/prettier#6423),
which passing hidden elements prints the same way without changing what renders.
It keeps the whitespace around the other hidden elements as written,
so a glued one borrows `>` even where nothing renders, and a spaced run breaks only at the space.
A `script` / `style` body renders nothing, so its end tag takes its own line even where the next sibling borrows its `>`.
Prettier's other block overrides for boxless elements (`param`, `source`, `track`) are kept:
they sit inside `object` / `video` / `audio`, whose children render only as fallback content.

## svg-text-content-inline

- Why: semantics (whitespace added between a `<text>`'s children renders: `H<tspan>2</tspan>O` reads "H 2 O")
- Pin: `tests/fixtures/html/svg-text-content-inline.html`

```html
<!-- input -->
<svg><text>H<tspan baseline-shift="sub">2</tspan>O</text></svg>

<!-- ours -->
<svg>
  <text>H<tspan baseline-shift="sub">2</tspan>O</text>
</svg>

<!-- prettier -->
<svg>
  <text>
    H
    <tspan baseline-shift="sub">2</tspan>
    O
  </text>
</svg>
```

An SVG `<text>` lays out its content as a line of text, so its descendants (`tspan`, `textPath`, `a`, ...) are inline:
whitespace between them is kept or omitted as written, as between HTML inline elements.
`<text>` itself stays a block, whose leading and trailing whitespace collapses away.
Prettier lays out every SVG element but `<svg>` as a block (prettier/prettier#17713, prettier/prettier#10121).
With `htmlWhitespaceSensitivity: "ignore"` they stay blocks, as HTML inline elements do.

## svg-xml-space-preserve

- Why: semantics (whitespace in an SVG `<text>` under `xml:space="preserve"` renders as written; prettier/prettier#10121)
- Pin: `tests/fixtures/html/svg-xml-space-preserve.html`

```html
<!-- input -->
<svg><text x="0" y="10" xml:space="preserve">  a  <tspan>b</tspan>  c</text></svg>

<!-- ours -->
<svg>
  <text x="0" y="10" xml:space="preserve">  a  <tspan>b</tspan>  c</text>
</svg>

<!-- prettier -->
<svg>
  <text x="0" y="10" xml:space="preserve">
    a
    <tspan>b</tspan>
    c
  </text>
</svg>
```

An SVG `<text>` (or an element in one) under `xml:space="preserve"`, on it or an SVG ancestor, keeps its content as written, as a `pre` does.
Browsers render every space of it, and a line break with its indentation as spaces.
They differ beyond the element itself: Gecko applies an ancestor's `preserve` and keeps it under a `xml:space="default"`, Blink does neither,
so any `preserve` above counts.
Prettier lays the content out as blocks, adding and removing whitespace that renders.

## dialog-out-of-flow

- Why: semantics (whitespace added on both sides of a `dialog` renders between its inline neighbors)
- Pin: `tests/fixtures/html/dialog-out-of-flow.html`
- Conformance:
  - `externals/prettier/html/tags/tags2.html`

```html
<!-- input -->
<main><b>a</b><dialog></dialog><b>b</b></main>

<!-- ours -->
<main><b>a</b><dialog></dialog><b>b</b></main>

<!-- prettier -->
<main>
  <b>a</b>
  <dialog></dialog>
  <b>b</b>
</main>
```

A `dialog` takes no room in its line: the UA stylesheet hides it while closed (`dialog:not([open])`)
and positions it absolutely while open, so whitespace around it is kept or omitted as written, as around a `script` (DIVERGENCES.md#script-display-none).
Its content has a box of its own, so it lays out as an inline-block's: line breaks inside its tags are free.
Prettier reads `dialog` as a block from the UA stylesheet's `display: block` and skips the `:not([open])` rule.
Between blocks, where it usually sits, the output is the same.

## nul-as-written

- Why: semantics (Prettier drops everything after a NUL between tags)
- Pin: `tests/fixtures/html/nul-byte/nul-as-written.html`

```html
<!-- input (`␀` is U+0000) -->
<p   a>b</p>
<p>c␀d</p>
<p   >e</p>

<!-- ours -->
<p a>b</p>
<p>c␀d</p>
<p>e</p>

<!-- prettier -->
<p a>b</p>
<p>c</p>
```

A NUL prints as written, as in every oxc formatter (CSS, Markdown, YAML and JS strings keep it too).
HTML makes it a parse error that browsers ignore in text (or replace with U+FFFD elsewhere), so the output reads as the input does.

## ignored-closing-end-once

- Why: semantics (Prettier prints the borrowed `>` twice; the second is text)
- Pin: `tests/fixtures/html/ignored-closing-end-once.html`

```html
<!-- input -->
<time><!-- prettier-ignore -->
<mark>
<input />
</mark></time>

<!-- ours -->
<time
  ><!-- prettier-ignore -->
  <mark>
<input />
</mark></time>

<!-- prettier: a `>` text after </mark> -->
<time
  ><!-- prettier-ignore -->
  <mark>
<input />
</mark>
></time>
```

A `prettier-ignore`d last child whose closing `>` its parent borrows prints its source without that `>`, which the parent prints right after it (DIVERGENCES.md#suppressed-end-tag-whole).
Prettier strips it only when the next sibling borrows it, so the parent prints it a second time.
A `prettier-ignore`d self-closing element lends nothing: its source's own end (`<br>`, `<br />`) prints with it, as written,
where Prettier prints the parent's `/>` after it too (`<b><!-- prettier-ignore --><br /></b>` prints `<br />/></b>`).
Nothing breaks right after it either, a line break there would render (`<img src="a">x`, `<img src="a"></span>`):
Prettier cuts its source short there instead (`src="a/>x`, `src="a">⏎/></span>`, `<svg   a="b" />x` printing `<svg   a="b"/>x`).
In Angular's `i18n` content too, a `prettier-ignore`d last child keeps its end tag whole (`</b  ></span>`), where Prettier prints `</b  >></span>`.

## conditional-comment-kept

- Why: invariant
- Pin: `tests/fixtures/html/conditional-comment-kept.html`

```html
<!-- input -->
<p>a<!--[if IE]><!--><SPAN><!--<![endif]-->b</SPAN>c</p>
<div><!-- prettier-ignore --><!--[if IE]><!--><p><!--<![endif]--></div>
<!-- prettier-ignore --><!--[if IE]><!--><span><!--<![endif]-->

<!-- ours -->
<p>a<!--[if IE]><!--><span><!--<![endif]-->b</span>c</p>
<div>
  <!-- prettier-ignore -->
  <!--[if IE]><!--><p><!--<![endif]-->
</div>
<!-- prettier-ignore --><!--[if IE]><!--><span><!--<![endif]-->

<!-- prettier -->
<p>a<span>b</span>c</p>
<div>
  <!-- prettier-ignore -->
  <!--[if IE]><!--><p>
</div>
<!-- prettier-ignore --><!--[if IE]><!--><span>
```

Prettier loses comments where an element after a conditional start (`<!--[if IE]><!-->`) takes the comments around its start tag as its own:
glued between texts, it is rebuilt into one text with them from its name and child alone;
with no end tag, a `prettier-ignore`d one is cut at its start tag, before the `<!--<![endif]-->` it took.
Ours rebuilds no such element into a text, and ends one with no end tag past the comment it took (`Tree::source_end`).
## suppressed-end-tag-whole

- Why: uniform-rule (same construct, same output: a suppressed node's start tag, which Prettier never breaks before)
- Pin: `tests/fixtures/html/suppressed-end-tag-whole.html`

```html
<!-- input -->
<p>
  Text
  <!-- prettier-ignore -->
  <a   href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">privacy link text</a>.
</p>
<p>
  Text
  <!-- prettier-ignore -->
  <a   href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">privacy link text</a><b>bold</b>
</p>
<p>
  Text
  <!-- prettier-ignore -->
  <a   href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{ privacyLink }}</a>.
</p>
<p>
  <!-- prettier-ignore -->
  <b   a>x</b  >y
</p>

<!-- ours -->
<p>
  Text
  <!-- prettier-ignore -->
  <a   href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">privacy link text</a>.
</p>
<p>
  Text
  <!-- prettier-ignore -->
  <a   href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">privacy link text</a><b
    >bold</b
  >
</p>
<p>
  Text
  <!-- prettier-ignore -->
  <a   href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{ privacyLink }}</a>.
</p>
<p>
  <!-- prettier-ignore -->
  <b   a>x</b  >y
</p>

<!-- prettier -->
<p>
  Text
  <!-- prettier-ignore -->
  <a   href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">privacy link text</a
  >.
</p>
<p>
  Text
  <!-- prettier-ignore -->
  <a   href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">privacy link text</a
  ><b>bold</b>
</p>
<p>
  Text
  <!-- prettier-ignore -->
  <a   href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{ privacyLink }}</a
  >.
</p>
<p>
  <!-- prettier-ignore -->
  <b   a>x</b>y
</p>
```

A `prettier-ignore`d node prints as written, both its tags whole: no line break goes inside its end tag, whatever is glued after it (`</a>.`, `</mark></time>`),
and the whitespace in it stays (`</b  >y`), as none goes inside its start tag (`123<a` stays glued) and its whitespace stays, as Prettier prints that one.
Where the line is long, a glued element after it breaks in its own tags instead (`</a><b` then `>bold</b` then `>`).
Prettier breaks before that `>` (`</a` then `>.`), but in Vue and Angular after an element holding only `{{ }}` and a space (prettier/prettier#20134), and the parent's in DIVERGENCES.md#ignored-closing-end-once.
Where the node glued after it prints that `>`, Prettier drops the whitespace before it (`</b>y`), and keeps it where the parent does.

## ignored-start-tag-as-written

- Why: invariant (prettier/prettier#20798)
- Pin: `tests/fixtures/html/ignored-start-tag-as-written.html`

```html
<!-- input -->
<div><!-- prettier-ignore --><SPAN   >foo</SPAN></div>
<div><!-- prettier-ignore --><IMG   src="a"></div>
<div><!-- prettier-ignore --><SpAn class="a"   >foo</SpAn> bar</div>

<!-- ours -->
<div><!-- prettier-ignore --><SPAN   >foo</SPAN></div>
<div><!-- prettier-ignore --><IMG   src="a"></div>
<div><!-- prettier-ignore --><SpAn class="a"   >foo</SpAn> bar</div>

<!-- prettier -->
<div><!-- prettier-ignore --><span   >foo</SPAN></div>
<div><!-- prettier-ignore --><img   src="a"></div>
<div><!-- prettier-ignore --><span class="a"   >foo</SpAn> bar</div>
```

The `prettier-ignore` comment's target is altered: Prettier lets the comment glued before it borrow the marker it starts with, and prints that marker normalized,
a known name lowercased; ours did so too, also for a doctype's `<!doctype` and a conditional comment's condition (`<!--[if   IE]>` printed `<!--[if IEIE]>`, the rest sliced by the shorter marker).
A suppressed node lends no opening marker, and stays glued to text before it, so all of it prints as written (prettier/prettier#20798 proposes the same).

## line-break-before-borrowed-end

- Why: invariant
- Pin: `tests/fixtures/html/line-break-before-borrowed-end.html`, `tests/fixtures/html/strict/line-break-before-borrowed-end.html`
- Conformance:
  - `externals/astro-examples/basics/src/components/Welcome.astro`

```html
<!-- input -->
<div><progress><progress>x</progress><wbr />
amet,

</progress><abbr></abbr></div>

<!-- ours, and Prettier's second pass -->
<div>
  <progress><progress>x</progress><wbr /> amet,</progress><abbr></abbr>
</div>

<!-- prettier -->
<div>
  <progress>
    <progress>x</progress><wbr />
    amet,</progress
  ><abbr></abbr>
</div>
```

Prettier's output is not a fixpoint: its second pass joins the lines the first broke.
A line break after a last child, before an end tag whose `>` is borrowed, does not count as one
(for an only child on its own line, or a hard line before a node with line breaks around it).
No printer can keep it there: the end tag follows on the same line, after a space where whitespace matters and right after the child otherwise.
Prettier counts it from the source, then its next pass no longer sees it and joins the lines.
Where that layout stays for other reasons, Prettier's first pass is stable and differs from ours.

## text-display-width

- Why: uniform-rule (text width is the display width; `oxc_formatter_core`'s FORMATTER_POLICY.md "Text width"; prettier/prettier#20081, prettier/prettier#20381)
- Pin: `tests/fixtures/html/text-display-width.html`
- Conformance:
  - `externals/vue-vben-admin/effects/layouts/src/authentication/icons/slogan.vue`

```html
<!-- input (print width 80; `{60 × U+00A0 U+200C}` stands for the characters) -->
<div>{60 × U+00A0 U+200C}</div>

<!-- ours -->
<div>{60 × U+00A0 U+200C}</div>

<!-- prettier -->
<div>
  {60 × U+00A0 U+200C}
</div>
```

```html
<!-- input (print width 100; `⇥` stands for a tab) -->
<svg><polygon fill="url(#SVGID_59_)" points="0,7.3 6.3,10.9 6.3,3.7 0,0 ⇥⇥⇥⇥⇥⇥⇥⇥" /></svg>

<!-- ours -->
<svg>
  <polygon
    fill="url(#SVGID_59_)"
    points="0,7.3 6.3,10.9 6.3,3.7 0,0 ⇥⇥⇥⇥⇥⇥⇥⇥"
  />
</svg>

<!-- prettier -->
<svg>
  <polygon fill="url(#SVGID_59_)" points="0,7.3 6.3,10.9 6.3,3.7 0,0 ⇥⇥⇥⇥⇥⇥⇥⇥" />
</svg>
```

Zero-width characters count as 0 toward the print width, so the text fits next to its tags.
Prettier counts the format characters (`U+200B..U+200F`, `U+FEFF`) as 1 and breaks.
An email template pads its preview text this way, NBSP alternating with zero-width characters.
A tab counts as `tabWidth`, where Prettier counts it as 0, so an attribute value padded with tabs breaks the tag.

## unclosed-at-end

- Why: semantics (an end tag added where a fragment ends changes the page it is joined into; prettier/prettier#17761, prettier/prettier#5665)
- Pin: `tests/fixtures/html/omitted-end-tag-at-eof.html`
- Conformance:
  - `externals/prettier/html/basics/broken-html.html`
  - `externals/prettier/html/prettier_ignore/unclosed2.html`
  - `externals/prettier/misc/embedded-language-formatting/in-javascript/test.js`

```html
<!-- input (header.html, closed by footer.html) -->
<html>
<body>
<div class="wrap">
<header>Site</header>

<!-- ours -->
<html>
  <body>
    <div class="wrap">
      <header>Site</header>

<!-- prettier -->
<html>
  <body>
    <div class="wrap">
      <header>Site</header>
    </div>
  </body>
</html>
```

An element left open at the end gets no end tag: it is a fragment that something else closes,
html-in-js joined with other templates (Prettier turns `` html`<div>` `` into `` html`<div></div>` ``),
or a partial `.html` file included before its closing counterpart (a header for a footer).
Prettier closes it where the fragment ends, which changes the page it is joined into.

## omitted-end-tag

- Why: uniform-rule (a normalization is applied only where it is known safe for every reader: `oxc_formatter_css`'s AGENTS.md "Case")
- Pin: `tests/fixtures/html/omitted-end-tag.html`
- Conformance:
  - `externals/prettier/angular/angular/real-world.component.html`
  - `externals/prettier/html/prettier_ignore/unclosed2.html`

```html
<!-- input -->
<ul>
  <li>one
  <li>two
</ul>

<!-- ours -->
<ul>
  <li>one
  <li>two
</ul>

<!-- prettier -->
<ul>
  <li>one</li>
  <li>two</li>
</ul>
```

An end tag the source omits where HTML closes the element (`</li>`, `</p>`) is not added.
To a browser reading the page the end tag changes nothing, but in a template the place HTML closes it may sit in a branch:

```html
{% if x %}<p>a{% else %}<p>b{% endif %}<div>
<!-- an end tag added before the second <p> lands in the else branch: a stray </p>, which makes an empty p -->
```

A blank line before the next sibling is the source's, counted from where the element's content ends.
Prettier counts from its start tag, so `<p>⏎  a⏎<div>` gets one (with the `</p>` it adds);
without the end tag, that would not be a fixpoint: a `<p>` whose content breaks onto lines of its own would get one on the next pass.

## pre-content-without-end-tag

- Why: semantics (whitespace in `pre`-like elements is content; prettier/prettier#16205)
- Pin: `tests/fixtures/html/pre-content-without-end-tag.html`

```html
<!-- input -->
<div><pre />
<b>x</b></div>
<pre><b>x</b> unclosed

<!-- ours -->
<div>
  <pre />
<b>x</b></div>
<pre><b>x</b> unclosed

<!-- prettier -->
<div>
  <pre />
  <b>x</b>
</div>
<pre>>
```

A `pre`, `listing`, `plaintext` or `xmp` holding markup without its end tag keeps its content as written, up to where HTML closes it.
`<pre />` reads as one: HTML ignores the `/` and the content up to an ancestor's end tag is inside it.
Prettier reads `<pre />` as self-closing and re-indents that content, adding whitespace to what `pre` renders;
a `pre` left open at the end loses its content to a stray `>`.

## tag-name-case

- Why: semantics (consumers other than an HTML parser tell names apart by case; prettier/prettier#16898)
- Pin: `tests/fixtures/html/tag-name-case.xhtml`

```html
<!-- input (an .xhtml file) -->
<DIV CLASS="a"><P>Text</P></DIV>

<!-- ours -->
<DIV CLASS="a"><P>Text</P></DIV>

<!-- prettier -->
<div class="a"><p>Text</p></div>
```

```js
// input
html`<A someThing="bla"></A>`;

// ours
html`<A someThing="bla"></A>`;

// prettier
html`<a someThing="bla"></a>`;
```

Tag and attribute names keep their case where a reader other than an HTML parser may read them: embedded HTML and XHTML.
In a `.html` file, whose reader is an HTML parser, the names Prettier knows print lowercase as it does (`src/tree/names.rs`).
Prettier lowercases them in embedded HTML and XHTML too, by the language alone:
- a framework's `html` tagged template is read by its own runtime, which tells `<A>` (a router component) from the element `<a>`;
- a code block labelled `html` often holds a template of another language (a Vue `<Button>`);
- an XML parser reads XHTML's names case-sensitively.

A Vue single-file component and Angular keep every name as written, as Prettier does.
A Vue file read as HTML (a root `<html>` or `<!doctype html>`) prints them as a `.html` file does, as Prettier does:
Vue's SFC compiler compiles none of it (`@vue/compiler-sfc` 3.5.45: `At least one <template> or <script> is required`), its reader is an HTML parser.

## angular-upper-case-html-after-doctype

- Why: uniform-rule (same construct, same output: `<!doctype html><html>`)
- Pin: `tests/fixtures/angular/angular-upper-case-html-after-doctype.component.html`
- Conformance:
  - `externals/prettier/angular/upper-case/upper-case-html-tag.html`

```html
<!-- input -->
<!doctype html><HTML></HTML>

<!-- ours -->
<!doctype html>
<HTML></HTML>

<!-- prettier -->
<!doctype html><HTML></HTML>
```

An Angular template's `<HTML>` is the `html` element, and prints as `<html>` does: on a line of its own after the doctype.
Its name keeps its case (DIVERGENCES.md#tag-name-case).
Angular's compiler looks a tag up case-insensitively too (`getHtmlTagDefinition`),
where `angular-html-parser` 10.13.0 changed the lookup to case-sensitive, so Prettier lays `<HTML>` out as an unknown inline element.

## prefixed-script-style

- Why: uniform-rule (same construct, same output: `<html:p>` and every other prefixed name, which Prettier lays out as an unknown element)
- Pin: `tests/fixtures/html/prefixed-script-style.html`
- Conformance:
  - `externals/prettier/html/basics/with-colon.html`

```html
<!-- input -->
<div><html:style>.a{color:red}</html:style></div>
<div>x<html:p>p</html:p>y</div>

<!-- ours -->
<div><html:style>.a{color:red}</html:style></div>
<div>x<html:p>p</html:p>y</div>

<!-- prettier -->
<div>
  <html:style
    >.a{color:red}</html:style
  >
</div>
<div>x<html:p>p</html:p>y</div>
```

In HTML, an element whose name has a `prefix:` is an unknown element, as browsers read it (the parser's DIVERGENCES.md, "Namespace prefixes"):
`<html:script>` and `<html:style>` too, whose content is text.
Prettier lays out every prefixed name so, but sees `script` / `style` through the prefix and puts them on their own lines.
A `prefix:` comes from XML namespaces; only an XML parser (XHTML, XUL, a standalone SVG) reads `html:script` as a script.
Angular's compiler reads a prefix as a namespace (`svg:rect`), and so does the Angular dialect.

## unquoted-value-with-slash

- Why: semantics (Prettier ends an unquoted value at `/`: `src=a.png/` becomes `src="a.png"`, another URL)
- Pin: `tests/fixtures/html/unquoted-value-with-slash.html`
- Conformance:
  - `externals/mdn-learn/structuring_content/basic_html_syntax/index.md`
  - `externals/vite/html/valid.html`

```html
<!-- input -->
<img src=a.png/>

<!-- ours -->
<img src="a.png/" />

<!-- prettier -->
<img src="a.png" />
```

```html
<!-- input -->
<a href=https://www.mozilla.org/>favorite website</a>

<!-- ours -->
<a href="https://www.mozilla.org/">favorite website</a>

<!-- prettier: error, Opening tag "a" not terminated -->
```

In HTML, an unquoted attribute value runs to whitespace or `>`, as browsers read it (the parser's DIVERGENCES.md, "Unquoted attribute values").
Prettier's parser also ends it at `/`: a value ending in `/` loses it and the tag self-closes,
and a `/` inside the value (a URL) leaves the rest of the tag unreadable, a parse error
(in a Markdown code block, the block is left as written).

## htm-closing-tag-as-written

- Why: uniform-rule (same construct, same output: an htm end tag Prettier prints as written outside a merged text)
- Pin: `tests/fixtures/html/htm-closing-tag-as-written.html`

```html
<!-- input -->
<span>a<b>x<//>c</span>

<!-- ours -->
<span>a<b>x<//>c</span>

<!-- prettier -->
<span>a<b>x</b>c</span>
```

htm's `<//>`, an end tag closing the innermost element, prints as written.
Prettier prints it as written too, except for an element it merges into the text around it, whose end tag it rebuilds from the element's name.

## end-tag-with-space-is-comment

- Why: semantics (HTML reads `</ div>` as a comment, so the element stays open)
- Pin: `tests/fixtures/html/end-tag-with-space-is-comment.html`

```html
<!-- input -->
<div>a</ div>b

<!-- ours -->
<div>a</ div>b

<!-- prettier -->
<div>a</div>
b
```

In HTML, `</` without a name right after it is a bogus comment, as in browsers, and prints as written.
Vue's and Angular's compilers read `</ div>` as an end tag, and so do those dialects.
Prettier reads it as an end tag and prints `</div>`, which closes the `div` there and moves what follows out of it.

## vue-element-gap-kind

- Why: semantics (Vue's `whitespace: 'condense'` drops whitespace with a line break between two elements and keeps a same-line one as a space)
- Pin: `tests/fixtures/vue/vue-element-gap-kind.vue`

```vue
<!-- input -->
<template>
  <ul>
    <li>
      <router-link to="/using-store">/using-store</router-link> — <b>universal</b>
      <code>reactive()</code> stores.
    </li>
  </ul>
  <p><span>a long enough first element here</span> <span>and a second one that does not fit</span></p>
</template>

<!-- ours -->
<template>
  <ul>
    <li>
      <router-link to="/using-store">/using-store</router-link> —
      <b>universal</b>
      <code>reactive()</code> stores.
    </li>
  </ul>
  <p>
    <span>a long enough first element here</span> <span
      >and a second one that does not fit</span
    >
  </p>
</template>

<!-- prettier -->
<template>
  <ul>
    <li>
      <router-link to="/using-store">/using-store</router-link> —
      <b>universal</b> <code>reactive()</code> stores.
    </li>
  </ul>
  <p>
    <span>a long enough first element here</span>
    <span>and a second one that does not fit</span>
  </p>
</template>
```

In Vue, whitespace between two sibling elements keeps its kind where it renders (between inline elements):
a line break stays a line break and a same-line space stays a space that never breaks.
Vue's compiler drops whitespace containing a line break between elements and condenses the rest to a space,
so Prettier's output renders `universal reactive()` (a space the source did not render) and `hereand` (losing one).
Where the render layer ignores the gap (next to a block), and at text edges, the layout is Prettier's.

## interpolation-element-as-text

- Why: uniform-rule (same construct, same output: an inline element holding text; prettier/prettier#20134, prettier/prettier#20440, prettier/prettier#9913, prettier/prettier#14315)
- Pin: `tests/fixtures/vue/interpolation-element-as-text.vue`
- Conformance:
  - `externals/prettier/vue/interpolation/ng-non-bindable.vue` (`<template><span>{{ }}</span></template>`)
  - `externals/prettier/angular/control-flow/for.html`
  - `externals/angular-devtools/projects/ng-devtools/src/lib/devtools-tabs/profiler/recording-timeline/visualizer-controls/visualizer-controls.component.html`
  - `externals/angular-devtools/projects/ng-devtools/src/lib/devtools-tabs/router-tree/router-details-row/route-details-row.component.html`
  - `externals/angular-devtools/src/app/demo-app/todo/home/todos.component.html`
  - `externals/bitwarden-license-web/pam/approvals/withdraw-approval-dialog/withdraw-approval-dialog.component.html`
  - `externals/bitwarden-web/billing/organizations/churn-mitigation-offer-dialog.component.html`

```vue
<!-- input -->
<template>
  <p>
    By continuing you agree to the <a href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{ privacyLink }} </a>.
  </p>
  <p>
    By continuing you agree to the <a href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">privacyLinkAAAAA </a>.
  </p>
  <template #replacement>
    <span v-else><code>{{ replacement.id }}</code></span>
  </template>
  <div><p>{{ a }}</p></div>
</template>

<!-- ours -->
<template>
  <p>
    By continuing you agree to the
    <a
      href="https://www.comfy.org/privacy"
      target="_blank"
      class="cursor-pointer"
      >{{ privacyLink }} </a
    >.
  </p>
  <p>
    By continuing you agree to the
    <a
      href="https://www.comfy.org/privacy"
      target="_blank"
      class="cursor-pointer"
      >privacyLinkAAAAA </a
    >.
  </p>
  <template #replacement>
    <span v-else><code>{{ replacement.id }}</code></span>
  </template>
  <div><p>{{ a }}</p></div>
</template>

<!-- prettier -->
<template>
  <p>
    By continuing you agree to the
    <a
      href="https://www.comfy.org/privacy"
      target="_blank"
      class="cursor-pointer"
      >{{ privacyLink }} </a>.
  </p>
  <p>
    By continuing you agree to the
    <a
      href="https://www.comfy.org/privacy"
      target="_blank"
      class="cursor-pointer"
      >privacyLinkAAAAA </a
    >.
  </p>
  <template #replacement>
    <span v-else
      ><code>{{ replacement.id }}</code></span
    >
  </template>
  <div>
    <p>{{ a }}</p>
  </div>
</template>
```

An inline element holding only `{{ }}` lays out with what is around it as one holding text (`<a>privacyLinkAAAAA </a>`), its closing `>` included
(but after a hug that broke, DIVERGENCES.md#hug-lent-closing-end):
where the line fits, its closing `>` stays with the text right after it, and the line breaks in the text.
An element holding text and `{{ }}` only, whatever its display, puts no element holding it on lines of its own,
as one holding text does (`<div><p>a</p></div>`), not as nested markup does.
Counted as markup, it would break an inline parent where only a borrowed `>` can (`<span v-else` then `><code>` on the next line), as Prettier does,
and a block parent onto lines of its own (`<p>{{ a }}</p>` on its own line), as Prettier does, and not for `<p>a</p>`.
Inside it, `{{ }}` glued to both tags hugs them and breaks within, as Prettier does: a word cannot.
Its opening tag follows the hug, as Prettier's: the `>` stays glued to `{{` unless the opening tag breaks (`<a⏎  href="…"⏎  >{{ x }}</a>`).
Prettier does both for `{{ }}`, not for text.
Since prettier/prettier#20134 Prettier keeps the `>` with what follows an element holding only `{{ }}` after a space (`</a>.`, `</b><i`), and not one holding text (`</a` then `>.`):
we break it where an element holding text does, here where `{{ }}` lays out as text (`{{ x }} </a>`);
after a hug, where the `>` goes is DIVERGENCES.md#hug-lent-closing-end.

What text does that `{{ }}` cannot is kept:
glued to words on both sides without attributes (`(<b>x</b>)`), an element holding text is one word with them,
while `{{ }}` is formatted, so it stays an element that breaks at the `>` (or inside the `{{ }}`).

## hug-lent-closing-end

- Why: uniform-rule (once a hug breaks, the line break before the `>` it lends goes only where what follows does not fit, as between a text's words; prettier/prettier#20134, prettier/prettier#20440)
- Pin: `tests/fixtures/vue/hug-lent-closing-end.vue`
- Conformance:
  - `externals/bitwarden-components/src/table/v2/bit-table-toolbar.component.html` (`}}<span …>{{ }}</span>{{ }}`)
  - `externals/bitwarden-web/admin-console/organizations/policies/policy-edit-definitions/organization-data-ownership.component.html` (`}}<a …>{{ }}</a>.`)

```vue
<!-- input -->
<template>
  <p>
    By continuing you agree to (<a href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{ privacyLink }}</a>).
  </p>
  <p>some words (<b>{{ a }}</b>).</p>
  <p>
    See <a href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{ privacyLink }}</a><i class="some long class names here">and some text that is long</i> more.
  </p>
</template>

<!-- ours -->
<template>
  <p>
    By continuing you agree to (<a
      href="https://www.comfy.org/privacy"
      target="_blank"
      class="cursor-pointer"
      >{{ privacyLink }}</a>).
  </p>
  <p>some words (<b>{{ a }}</b>).</p>
  <p>
    See
    <a
      href="https://www.comfy.org/privacy"
      target="_blank"
      class="cursor-pointer"
      >{{ privacyLink }}</a
    ><i class="some long class names here">and some text that is long</i> more.
  </p>
</template>

<!-- prettier -->
<template>
  <p>
    By continuing you agree to (<a
      href="https://www.comfy.org/privacy"
      target="_blank"
      class="cursor-pointer"
      >{{ privacyLink }}</a
    >).
  </p>
  <p>
    some words (<b>{{ a }}</b
    >).
  </p>
  <p>
    See
    <a
      href="https://www.comfy.org/privacy"
      target="_blank"
      class="cursor-pointer"
      >{{ privacyLink }}</a><i class="some long class names here"
      >and some text that is long</i
    >
    more.
  </p>
</template>
```

A hug (an element whose only child is an interpolation glued to both its tags, AGENTS.md "Interpolations") lends its end tag's `>` to the node glued after it (`}}</a` then `>.`).
While the hug is flat, the line break before that `>` is the separator after any element, weighed with what follows (`(<b>{{ a }}</b>).` stays on its line).
Once the hug breaks, its breaking says nothing of that line break, which goes there only where what follows cannot start on the line, with what is glued to it, as the line break between a text's words does:
an element or an interpolation as a whole, else it would break inside first; a text by its first word, its fill breaking after it; a comment or an ICU expression by its first line, as it never breaks.
So in a parent breaking each child onto lines of its own (`ul`, `select`, a table), where a flat hug's separator is that parent's line break.
A suppressed hug is no hug: its end tag stays whole (DIVERGENCES.md#suppressed-end-tag-whole).
An element holding text whose tag broke keeps Prettier's `</a` then `>.` (DIVERGENCES.md#interpolation-element-as-text): the rule is a hug's, whose content breaks inside it.

Prettier's pin keeps that `>` with whatever follows an element holding only `{{ }}` after a space, flat or broken (prettier/prettier#20134):
the hug or what follows breaks instead, or the line overflows (`}}</a><i class="…"` then `>…</i` then `>`); after no space it breaks before it, even on a line that fits (`(<b>{{ a }}</b` then `>).`).
Prettier `main` puts a soft line break before a text in every position, and none before another node after a space (prettier/prettier#20440).

## vue-block-unicode-whitespace

- Why: semantics (a Markdown paragraph of a non-ASCII space renders)
- Pin: `tests/fixtures/vue/vue-block-unicode-whitespace.vue`
- Conformance:
  - `externals/prettier/vue/multiparser/snippet: non-space`

```vue
<!-- input (`␣` stands for U+2005) -->
<custom lang="markdown">
 ␣ 
</custom>

<!-- ours -->
<custom lang="markdown">
 ␣
</custom>

<!-- prettier -->
<custom lang="markdown"></custom>
```

A Vue block's content is empty when it holds only ASCII whitespace, as the parser reads any text (NBSP is content);
the block's language formats the rest.
Prettier empties it when it holds only JS whitespace (`/^\s*$/`), and drops a character its language reads.

## angular-glued-block-markers

- Why: semantics (whitespace added around a block marker renders between the content it joins; prettier/prettier#16577, prettier/prettier#19020)
- Pin: `tests/fixtures/angular/angular-glued-block-markers.component.html`
- Conformance:
  - `externals/prettier/angular/control-flow/after-close-tag.html` (`</app-tweet-item>@if`)
  - `externals/prettier/angular/control-flow/chid.html`
  - `externals/prettier/angular/let-declaration/valid-from-tokenizer-test.html` (`@defer {@let foo = 123 + 456;}`)

```html
<!-- input -->
<p>a@if (x) {b}c</p>
<span>@if (test) {text}</span>
<span>
  @if (test) {text}
</span>

<!-- ours -->
<p>a@if (x) {b}c</p>
<span>@if (test) {text}</span>
<span>
  @if (test) {text}
</span>

<!-- prettier -->
<p>
  a
  @if (x) {
    b
  }
  c
</p>
<span>
  @if (test) {
    text
  }
</span>
<span>
  @if (test) {
    text
  }
</span>
```

An Angular control flow block makes no box: its markers (`@if (x) {`, `}`) render nothing,
so the whitespace on both sides of a marker is one run between the content around it.
Where that run is significant and empty, the markers stay glued to their neighbors;
otherwise a block is laid out on its own lines, as Prettier does.
The whitespace outside a marker is in the run only in a text next to the block: Angular drops a whitespace-only text (`preserveWhitespaces: false`),
so `<span>⏎  @if (test) {text}` renders `text` with no space, and its body stays glued; under `preserveWhitespaces: true` (invisible to the formatter) it renders the same.
A body's edge is outside a marker the same way: Angular drops a whitespace-only text there too,
so `@if (x) {<icon-x />⏎  }{{ label }}` keeps `}` glued to `{{ label }}`; a text's own edge whitespace is not dropped, so `a@if (x) {b }c` stays on its own lines.
An empty block's body is in the run too: whitespace there renders only when the block does,
so it is kept (`a@if (x) { }b`) unless the run has whitespace outside the block, and none is added (`a@if (x) {}@else {}b`).
Prettier always breaks around a block, which turns `abc` into `a b c` (and adds spaces inside the `span`).

## angular-let-no-marker

- Why: semantics (Prettier's output fails to re-parse: a tag's `>` moves past the `@let`, `</b@let y = 1;`)
- Pin: `tests/fixtures/angular/angular-let-no-marker.component.html`

```html
<!-- input -->
<p>a <b>x</b>@let y = 1; c</p>
<p>a@let y = 1;<b>x</b></p>
<p>{{ x }}@let y = 1;</p>

<!-- ours -->
<p>a <b>x</b>@let y = 1; c</p>
<p>a@let y = 1;<b>x</b></p>
<p>{{ x }}@let y = 1;</p>

<!-- prettier -->
<p>a <b>x</b@let y = 1; c</p>
<p>a<undefined@let y = 1;><b>x</b></p>
<p>{{ x @let y = 1;</p>
```

A `@let` has no tags, so it lends no marker: what is glued to it stays glued, and a line break goes only in a marker it borrows,
as text borrows one (`</b⏎  >@let`, `>@let …;</span⏎>`).
Prettier lends the `@let` a tag's markers, which print around the declaration or as `undefined`.

## angular-time-parameter-before-paren

- Why: semantics (Angular reads the whitespace before the `)` as part of the last parameter, and reports a time with it: `Could not parse time value`)
- Pin: `tests/fixtures/angular/angular-time-parameter-before-paren.component.html`
- Drop when: `@angular/compiler`'s `parseDeferredTime` trims its value

```html
<!-- input (printWidth: 80) -->
@defer (on viewport) {
  <p>x</p>
} @loading (after 100000000000000000000000000000ms; minimum 1000000000000000000000000000000000ms) {
  <p>loading</p>
}

<!-- ours -->
@defer (on viewport) {
  <p>x</p>
} @loading (
  after 100000000000000000000000000000ms;
  minimum 1000000000000000000000000000000000ms) {
  <p>loading</p>
}

<!-- prettier -->
@defer (on viewport) {
  <p>x</p>
} @loading (
  after 100000000000000000000000000000ms;
  minimum 1000000000000000000000000000000000ms
) {
  <p>loading</p>
}
```

The parameters of `@placeholder` and `@loading` break as other blocks' do, but the `)` stays right after the last one.
Angular's lexer ends the last parameter at the `)`, the whitespace before it included,
and these two blocks read their times with an anchored pattern (`@angular/compiler` 22.2.5's `parseDeferredTime`), so Prettier's output does not compile.
Other blocks read their parameters through a lexer that skips the whitespace, and keep the `)` on a line of its own.

## angular-multiline-as-written-width

- Why: cost
- Pin: `tests/fixtures/angular/angular-multiline-as-written-width.component.html`
- Drop when: the core printer can measure a multi-line `Text` as a whole, the way Prettier measures a string

```html
<!-- input (printWidth: 80) -->
<div>
  @defer (on viewport({
      trigger: triggerXXXXXXXX,
    }); prefetch on idle) {
    <p>x</p>
  }
</div>

<!-- ours: as is -->

<!-- prettier -->
<div>
  @defer (
    on viewport({
      trigger: triggerXXXXXXXX,
    });
    prefetch on idle
  ) {
    <p>x</p>
  }
</div>
```

```html
<!-- input (printWidth: 80) -->
@let x = foo(
  aaaaaaaaaaaaaaaaaaaaaaaaa,
  bbbbbbbbbbbbbbbbbbbbbbbbb,
  ccccccccccccccccccccccccc
);

<!-- ours: as is -->

<!-- prettier (embeddedLanguageFormatting: off) -->
@let x =
  foo(
  aaaaaaaaaaaaaaaaaaaaaaaaa,
  bbbbbbbbbbbbbbbbbbbbbbbbb,
  ccccccccccccccccccccccccc
);
```

A block's parameters printed as written (`@placeholder`'s, `@loading`'s, any block's whose code does not format, with no dispatcher too) break where they do not fit on one line.
Prettier measures a parameter holding a line break by its lines' widths summed, the core printer up to its first line break (`oxc_formatter_core`'s FORMATTER_POLICY.md "Text width").
Ours sums them from column 0, the block's column being unknown when building the IR:
a top-level block matches, a nested one pushed over only by its column stays on one line.
A `@let` value printed as written (with no dispatcher, or a comment in it) breaks after the `=` by its first line only, where Prettier sums its lines.
Layout-only, and only for a parameter holding a line break or such a value printed as written: the Angular externals hold neither.

## angular-block-name-with-line-break

- Why: semantics (Angular reads `@else⏎ if` as an unknown block, a compile error, and `@else if` as an else-if branch)
- Pin: `tests/fixtures/angular/angular-block-name-with-line-break.component.html`

```html
<!-- input -->
@if (a) {
  x
} @else
 if (b) {
  y
}

<!-- ours -->
@if (a) {
  x
}
@else
 if (b) {
  y
}

<!-- prettier -->
@if (a) {
  x
} @else if (b) {
  y
}
```

A block name holding a line break prints as written, on its own line, as an unknown block: Angular's compiler reports `Unrecognized block @else`.
Prettier collapses the name to `else if` and joins it to the previous block, turning the error into an else-if branch.
Whitespace without a line break (`@else   if`) is collapsed, as Angular reads it.

## angular-ignored-block-chain

- Why: invariant
- Pin: `tests/fixtures/angular/angular-ignored-block-chain.component.html`
- Conformance:
  - `externals/prettier/angular/control-flow/ignore.html`

```html
<!-- input -->
<!-- prettier-ignore -->
@if (a) {   x } @else if (b) {   y } @else {   z }

<!-- ours -->
<!-- prettier-ignore -->
@if (a) {   x } @else if (b) {   y } @else {   z }

<!-- prettier -->
<!-- prettier-ignore -->
@if (a) {   x }
@else if (b) {
  y
} @else {
  z
}
```

A `prettier-ignore` before a block covers the blocks that continue it (`@else if`, `@else`, `@empty`, `@placeholder`, …), up to the last `}`:
Angular's compiler reads them as one block with branches, as an `if` statement with its `else` is in JS.
Prettier ignores the first block only, so the comment loses the rest of its target.
A comment between two of them ends the chain there, and what follows is formatted.

## angular-start-tag-line-comment-end

- Why: semantics (Angular reads a `//` start-tag comment up to the line break, the tag's `>` in it)
- Pin: `tests/fixtures/angular/angular-start-tag-line-comment-end/angular-start-tag-line-comment-end.component.html`

```html
<!-- input, bracketSameLine: true -->
<div a // c
></div>
<img // c
/>

<!-- ours -->
<div
  a // c
></div>
<img
  // c
/>

<!-- prettier -->
<div
  a
  // c></div>
<img
  // c />
```

A line break always follows a `//` comment in a start tag, `bracketSameLine` or not.
Prettier puts the `>` on the comment's line, where it is part of the comment: the tag is no longer closed, a parse error.

## angular-start-tag-line-comment-placement

- Why: uniform-rule (comment position kept)
- Pin: `tests/fixtures/angular/angular-start-tag-line-comment-placement.component.html`

```html
<!-- input -->
<div a="1" // c
  b="2"></div>

<!-- ours -->
<div
  a="1" // c
  b="2"
></div>

<!-- prettier -->
<div
  a="1"
  // c
  b="2"
></div>
```

A `//` start-tag comment on the line of the attribute before it stays on that line; one on a line of its own stays so.
Prettier puts every start-tag comment on a line of its own, so a same-line one changes line.
One right after the tag name (`<div // c`) moves to its own line, as after any opening delimiter.

## angular-i18n-content-as-written

- Why: semantics (Angular's message ID hashes a message as written: an `i18n` element's content, an `i18n-x` value, an ICU expression; angular/angular#13114, prettier/prettier#8338, oxc-project/oxc#29059)
- Pin: `tests/fixtures/angular/angular-i18n-content-as-written.component.html`
- Conformance:
  - `externals/prettier/angular/angular/attributes.component.html`
  - `externals/prettier/angular/icu-expression/*`
  - `externals/angular-adev/content/examples/i18n/src/app/app.component.html`

```html
<!-- input -->
<p i18n>  Hello   <b>world</b>
  {count, plural, =0 {none} other {many}}  </p>
<p i18n-title title="  a   {{ b }}  " i18n="A description longer than the line, which Prettier fills over lines of its own">x</p>

<!-- ours -->
<p i18n>  Hello   <b>world</b>
  {count, plural, =0 {none} other {many}}  </p>
<p
  i18n-title
  title="  a   {{ b }}  "
  i18n="A description longer than the line, which Prettier fills over lines of its own"
>x</p>

<!-- prettier -->
<p i18n>Hello <b>world</b> {count, plural, =0 {none} other {many}}</p>
<p
  i18n-title
  title="  a   {{ b }}  "
  i18n="
    A description longer than the line, which Prettier fills over lines of its
    own
  "
>
  x
</p>
```

The content of an element with `i18n` prints as written, a custom ID (`i18n="@@id"`) or not; its start tag is formatted.
The message's ID is a hash of its text, whitespace included (`@angular/compiler` 22.2.5's `parseTemplate`):
`<p i18n>Hello <b>world</b></p>` and `<p i18n>⏎  Hello <b>world</b>⏎</p>` are two messages,
so reformatting the content silently drops its existing translations.
So does an attribute's value marked by `i18n-x` (`i18n-title` for `title`), its `{{ }}` too,
and an ICU expression (`{count, plural, …}`), which is a message of its own outside an `i18n` element.
The `i18n` value itself prints as written: its meaning (`meaning|`) is hashed into the ID too;
its description is not, but is the text the extraction gives translators, in the same value.

## angular-non-bindable-attributes-as-written

- Why: semantics (Angular reads every attribute under `ngNonBindable` as a plain one, the DOM value as written)
- Pin: `tests/fixtures/angular/angular-non-bindable-attributes-as-written.component.html`

```html
<!-- input -->
<div ngNonBindable><span [x]="a+b" title="{{a+b}}">@if(foo){bar}</span></div>

<!-- ours -->
<div ngNonBindable><span [x]="a+b" title="{{a+b}}">@if(foo){bar}</span></div>

<!-- prettier -->
<div ngNonBindable><span [x]="a + b" title="{{ a + b }}">@if(foo){bar}</span></div>
```

Under an element with `ngNonBindable`, Angular binds nothing (`@angular/compiler` 22.2.5's `NonBindableVisitor`):
its blocks, `@let` and `{{ }}` are text (as for Prettier, prettier/prettier#20066), and an attribute is a DOM attribute,
which Prettier formats as a binding (`[x]` is `a+b`, `a + b` after Prettier). The element's own attributes are bound, and format.


## svelte-author-line-breaks

- Why: uniform-rule (same construct, same output: an element's children in HTML, Vue and Angular, whose edges render no whitespace in a block element either)
- Pin: `tests/fixtures/svelte/author-line-breaks.svelte`
- Conformance:
  - `externals/appwrite-console/account/sendVerificationEmailModal.svelte`
  - `externals/appwrite-console/avatarGroup.svelte`
  - `externals/appwrite-console/backupRestoreBox.svelte`
  - `externals/appwrite-console/billing/alerts/markedForDeletion.svelte`
  - `externals/appwrite-console/billing/alerts/missingPaymentMethod.svelte`
  - `externals/appwrite-console/billing/alerts/paymentProcessing.svelte`
  - `externals/appwrite-console/billing/alerts/projectsAtRisk.svelte`
  - `externals/appwrite-console/billing/couponInput.svelte`
  - `externals/appwrite-console/billing/emptyCardCloud.svelte`
  - `externals/appwrite-console/billing/estimatedTotalBox.svelte`
  - `externals/appwrite-console/billing/planComparisonBox.svelte`
  - `externals/appwrite-console/billing/selectPaymentMethod.svelte`
  - `externals/appwrite-console/billing/usageRates.svelte`
  - `externals/appwrite-console/creditCardInfo.svelte`
  - `externals/appwrite-console/csvExportBox.svelte`
  - `externals/appwrite-console/csvImportBox.svelte`
  - `externals/appwrite-console/customId.svelte`
  - `externals/appwrite-console/domains/cnameTable.svelte`
  - `externals/appwrite-console/domains/recordTable.svelte`
  - `externals/appwrite-console/filePicker.svelte`
  - `externals/appwrite-console/filters/filters.svelte`
  - `externals/appwrite-console/git/connectBehaviour.svelte`
  - `externals/appwrite-console/git/connectRepoModal.svelte`
  - `externals/appwrite-console/git/deploymentDomains.svelte`
  - `externals/appwrite-console/git/deploymentSource.svelte`
  - `externals/appwrite-console/git/repositoryCard.svelte`
  - `externals/appwrite-console/limit.svelte`
  - `externals/appwrite-console/logs/loggingAlert.svelte`
  - `externals/appwrite-console/logs/logsRequest.svelte`
  - `externals/appwrite-console/logs/logsResponse.svelte`
  - `externals/appwrite-console/organizationUsageLimits.svelte`
  - `externals/appwrite-console/paginator.svelte`
  - `externals/appwrite-console/permissions/roles.svelte`
  - `externals/appwrite-console/permissions/team.svelte`
  - `externals/appwrite-console/permissions/user.svelte`
  - `externals/appwrite-console/regionEndpoint.svelte`
  - `externals/appwrite-console/roles/default.svelte`
  - `externals/appwrite-console/roles/roles.svelte`
  - `externals/appwrite-console/sidebar.svelte`
  - `externals/appwrite-console/uploadBox.svelte`
  - `externals/appwrite-console/variables/createVariableModal.svelte`
  - `externals/appwrite-console/variables/updateVariableModal.svelte`
  - `externals/appwrite-console/variables/variableEditorModal.svelte`
  - `externals/plugin-svelte/inline-element-break-long-nonewline.svelte`
  - `externals/plugin-svelte/inline-element-break-long.svelte`
  - `externals/plugin-svelte/inline-element-content-on-own-lines.svelte`
  - `externals/plugin-svelte/inline-element-with-hardline.svelte`
  - `externals/plugin-svelte-printer/empty-elements.svelte`
  - `externals/plugin-svelte-printer/empty-elements-no-newline.svelte`
  - `externals/plugin-svelte-printer/hug-content-edge-cases.svelte`
  - `externals/plugin-svelte-printer/inline-element-single-text.svelte`
  - `externals/plugin-svelte-printer/single-attribute-per-line.svelte`
  - `externals/plugin-svelte-printer/single-attribute-per-line-bracket-no-new-line.svelte`

```svelte
<!-- input -->
<div class="rounded-lg bg-muted">
  Item {item}
</div>
<button class="bg-transparent"> Copy to clipboard </button>

<!-- ours -->
<div class="rounded-lg bg-muted">Item {item}</div>
<button class="bg-transparent">Copy to clipboard</button>

<!-- prettier -->
<div class="rounded-lg bg-muted">
  Item {item}
</div>
<button class="bg-transparent"> Copy to clipboard </button>
```

The children lay out by the print width, as an element's do in HTML, Vue and Angular: a line break at their edges or in a text is whitespace like any other,
an inline element moves to the next line whole where the text before it fills the line (`Wrong email?⏎<Link …>`),
and the whitespace at an element's edges goes, which Svelte trims (`clean_nodes`), but in `pre`, `textarea` and `<svelte:head>`'s `title`
and under `<svelte:options preserveWhitespace />`, where the compiler keeps it, or `htmlWhitespaceSensitivity: "strict"`, which reads it as kept (`DialectRules::fragment_edges_trimmed`),
and it renders as in HTML: by the element's display under `"css"`, as an inline element's under `"strict"`.
`prettier-plugin-svelte` keeps the author's line breaks at a content's edges only where it holds more than one node:
`<div>⏎  Item {item}⏎</div>` keeps them and `<div>⏎  Item⏎</div>` goes on one line, which Svelte renders the same.
It keeps the whitespace there too, and fills a text past the print width after a `{}` (`…{$organization.name} organization have been paused.` at 85 columns of 80).

## svelte-class-whitespace

- Why: uniform-rule (same construct, same output: an element's `class` in HTML, Vue, Angular and Astro, DIVERGENCES.md#class-ascii-whitespace)
- Pin: `tests/fixtures/svelte/class-and-quotes.svelte`
- Conformance:
  - `externals/plugin-svelte/attribute-with-linebreaks.svelte`
  - `externals/plugin-svelte/attributes-class.svelte`

```svelte
<!-- input -->
<p class="a  b
  c">x</p>

<!-- ours -->
<p class="a b c">x</p>

<!-- prettier -->
<p
  class="a b
  c"
>
  x
</p>
```

A `class` holding no `{}` collapses to its names one space apart, as in every dialect (as written under `sortTailwindcss.preserveWhitespace`);
one holding a `{}` keeps its text as written, where `a{b}` and `a {b}` name different classes,
as Angular's holding a `{{ }}` and a template literal in Vue's `:class` or Astro's `class={}` do.
`prettier-plugin-svelte` keeps the whitespace before the first name, and collapses some of a value holding a `{}` (`"  a b {c}  d"`).
`prettier-plugin-svelte` keeps a `class`'s line breaks, and all of a `<svelte:element>`'s whitespace, which ours collapses as an element's.
A component's (`<svelte:component>` and `<svelte:self>` too) is a prop, which prints as written;
a custom element's (`<my-el>`) is an element's, which its compiler writes into the markup (its `class` collapsed too, as Astro's: DIVERGENCES.md#astro-component-prop-as-written).

## svelte-attribute-quotes

- Why: semantics (`prettier-plugin-svelte`'s `"` ends a value holding one)
- Pin: `tests/fixtures/svelte/class-and-quotes.svelte`

```svelte
<!-- input -->
<p title='it"s'>y</p>

<!-- ours -->
<p title='it"s'>y</p>

<!-- prettier -->
<p title="it"s">y</p>
```

An attribute's quote follows the rule of every dialect, a directive's text-only value's too (`style:color='"red"'`): `"`, or `'` for a value holding a `"` and no `'`.
A value of text and `{}` takes `"`, its text's `"` as `&quot;`, which Svelte reads back (`"a&quot;b {c}"`), as Prettier prints an Angular value of text and `{{ }}`:
the code, which Svelte reads unescaped, cannot hold an entity, and its strings take `'` (apps/oxfmt/DIVERGENCES.md#svelte-attribute-code-quotes).
`prettier-plugin-svelte` always writes `"`, which ends the value at the one it holds.

## svelte-range-ignore-as-comments

- Why: uniform-rule (the suppression comments a language takes are Prettier's: a range in Markdown only)
- Pin: `tests/fixtures/svelte/ignore-ranges.svelte`
- Conformance:
  - `externals/plugin-svelte/prettier-ignore-range-1.svelte`
  - `externals/plugin-svelte/prettier-ignore-range-2.svelte`
  - `externals/plugin-svelte/prettier-ignore-ranges-and-lines.svelte`
  - `externals/plugin-svelte-printer/prettier-ignore-range.svelte`

```svelte
<!-- input -->
<!-- prettier-ignore-start -->
<div      > format madness here </div>
<!-- prettier-ignore-end -->

<!-- ours -->
<!-- prettier-ignore-start -->
<div>format madness here</div>
<!-- prettier-ignore-end -->

<!-- prettier -->
<!-- prettier-ignore-start -->
<div      > format madness here </div>
<!-- prettier-ignore-end -->
```

`<!-- prettier-ignore-start -->` and `<!-- prettier-ignore-end -->` are comments, which keep nothing as written;
`<!-- prettier-ignore -->` keeps the node after it, as in every language.
Prettier itself takes a range in Markdown only, as ours does (`oxc_formatter_markdown`);
`prettier-plugin-svelte` takes one among a component's root nodes. A range in every language, or in every htmlish dialect, would be one change.

## svelte-region-markers-as-comments

- Why: uniform-rule (only a suppression comment's text decides how it prints)
- Pin: `tests/fixtures/svelte/sort-order/region-markers.svelte`
- Conformance:
  - `externals/plugin-svelte/region-markers.svelte`
  - `externals/plugin-svelte-printer/region-markers.svelte`

```svelte
<!-- input, `svelte.sortOrder: "options-scripts-markup-styles"` -->
<!-- #region STYLES -->
<style></style>
<!-- #endregion -->

<body></body>

<!-- ours -->
<!-- #endregion -->

<body></body>

<!-- #region STYLES -->
<style></style>

<!-- prettier -->
<body></body>

<!-- #region STYLES -->
<style></style>
<!-- #endregion -->
```

A section sorted moves with the comments right before it, and the comments ending the markup lead the section printed after it,
whatever their text: a `<!-- #endregion -->` after a section is the markup's, which the sort leaves in place.
`prettier-plugin-svelte` moves a `#endregion` right after a section with it, so that a `#region` … `#endregion` pair around the section stays one.

## svelte-start-tag-comment-placement

- Why: uniform-rule (comment position kept)
- Pin: `tests/fixtures/svelte/start-tag-comment.svelte`
- Conformance:
  - `externals/plugin-svelte-printer/attribute-comment.svelte`

```svelte
<!-- input -->
<p a // c
 /* d > e */ b>x</p>
<div class="a" // trailing
  id="b">x</div>

<!-- ours -->
<p
  a // c
  /* d > e */
  b
>
  x
</p>
<div
  class="a" // trailing
  id="b"
>
  x
</div>

<!-- prettier -->
<p
  a
  // c
  /* d > e */ b
>
  x
</p>
<div
  class="a"
  // trailing
  id="b"
>
  x
</div>
```

A `//` start-tag comment on the line of the attribute before it stays on that line, one on a line of its own stays so,
and a broken start tag puts each attribute and comment on a line of its own, as in Angular (DIVERGENCES.md#angular-start-tag-line-comment-placement) and Astro's `html`.
A start tag holding block comments only stays on one line where it fits (`<div class="a" /* c */>x</div>`).
`prettier-plugin-svelte` moves a same-line `//` comment to a line of its own but before the `>` (`a // c⏎>`), glues a block comment to the attribute after it,
and breaks a start tag holding any comment.

## svelte-start-tag-line-comment-end

- Why: semantics (Svelte reads a `//` start-tag comment up to the line break, a `>` in it)
- Pin: `tests/fixtures/svelte/html-layout/start-tag-line-comment.svelte`
- Conformance:
  - `externals/plugin-svelte-printer/attribute-comment-without-attributes.svelte`

```svelte
<!-- input, bracketSameLine: true -->
<div class="a" // c
></div>

<!-- ours -->
<div
  class="a" // c
></div>

<!-- prettier -->
<div
  class="a"> // c
</div>
```

A line break always follows a `//` comment in a start tag, `bracketSameLine` or not, as in Angular (DIVERGENCES.md#angular-start-tag-line-comment-end).
`prettier-plugin-svelte` puts the `>` before the comment under `bracketSameLine`, where the comment is the element's text, which renders.

## svelte-sort-order-fixpoint

- Why: invariant
- Pin: `tests/fixtures/svelte/sort-order/trailing-comment.svelte`

```svelte
<!-- input -->
<style>
  h1 { color: red; }
</style>
<h1>a</h1>
<!-- trailing -->

<!-- ours -->
<h1>a</h1>

<!-- trailing -->

<style>
  h1 { color: red; }
</style>

<!-- prettier -->
<h1>a</h1>
<!-- trailing -->

<style>
  h1 { color: red; }
</style>
```

`prettier-plugin-svelte` (and rsvelte, which prints the same) is not a fixpoint here:
its output puts the comment ending the markup right before the `<style>`, which the next pass moves with it, a blank line added before it.
Ours prints that second pass at once: the comments ending the markup lead the part printed right after them.

## svelte-sort-order-gap-kept

- Why: semantics (`prettier-plugin-svelte` glues the texts around a part it takes out)
- Pin: `tests/fixtures/svelte/sort-order/gap-across-part.svelte`

```svelte
<!-- input -->
foo

<style>p{}</style>bar

<!-- ours -->
foo bar

<style>p{}</style>

<!-- prettier -->
foobar

<style>
  p {
  }
</style>
```

The markup left by the root's parts taken out reads as one flow, as the plugin reads it (`tree/build/svelte.rs`): the texts around a part join into one,
and the whitespace around the parts is one gap, the last there, as the plugin trims a text before a part and joins the next to it
(`<p>a</p>⏎<style />⏎⏎<p>b</p>` keeps the blank line, `<p>a</p>⏎⏎<style />⏎<p>b</p>` does not).
Where none follows the parts, the whitespace before them is the gap: the plugin drops it, gluing what Svelte renders apart (`foo bar` to `foobar`).

## svelte-head-as-head

- Why: uniform-rule (same construct, same output: a `head` element's)
- Pin: `tests/fixtures/svelte/svelte-head.svelte`
- Conformance:
  - `externals/plugin-svelte/head-title-keep-hugging.svelte`

```svelte
<!-- input -->
<svelte:head><title>{title} | Site</title><meta name="description" content={description} /><link rel="canonical" href="https://example.com/very/long/path" /></svelte:head>

<!-- ours -->
<svelte:head>
  <title>{title} | Site</title>
  <meta name="description" content={description} />
  <link rel="canonical" href="https://example.com/very/long/path" />
</svelte:head>

<!-- prettier -->
<svelte:head>
  <title>{title} | Site</title><meta
    name="description"
    content={description}
  /><link rel="canonical" href="https://example.com/very/long/path" />
</svelte:head>
```

`<svelte:head>`'s content renders in the document's `head`, so it lays out as `head`'s does: each child on its own line, whitespace between them rendering nothing.
`<svelte:window>`, `<svelte:body>`, `<svelte:document>` and `<svelte:options>` render nothing where they are written either, as `head`.
`prettier-plugin-svelte` lays out `<svelte:head>`'s content as inline elements', borrowing their tag markers.

## svelte-pre-with-markup-as-written

- Why: uniform-rule (same construct, same output: Vue's and Angular's `{{ }}` in a `pre` holding markup)
- Pin: `tests/fixtures/svelte/pre-with-markup.svelte`
- Conformance:
  - `externals/plugin-svelte/pre-mustache.svelte`

```svelte
<!-- input -->
<pre>a {JSON.stringify({   foo:1},null,  2)} <code>{  c  }</code></pre>
<pre><code><span class="keyword">{token.keyword}</span> <span class="name">{highlight(token.source, {
  language: token.language,
  lineNumbers: true,
})}</span><span class="punctuation">{token.punctuation}</span></code></pre>

<!-- ours -->
<pre>a {JSON.stringify({   foo:1},null,  2)} <code>{  c  }</code></pre>
<pre><code><span class="keyword">{token.keyword}</span> <span class="name">{highlight(token.source, {
  language: token.language,
  lineNumbers: true,
})}</span><span class="punctuation">{token.punctuation}</span></code></pre>

<!-- prettier -->
<pre>a {JSON.stringify({ foo: 1 }, null, 2)} <code>{c}</code></pre>
<pre><code
    ><span class="keyword">{token.keyword}</span> <span class="name"
      >{highlight(token.source, {
        language: token.language,
        lineNumbers: true,
      })}</span
    ><span class="punctuation">{token.punctuation}</span></code
  ></pre>
```

A `pre` holding markup prints as written between its tags, its `{}` too, as Prettier prints a Vue or Angular `pre` with its `{{ }}`
(`shouldPreserveContent`: laid out, its markup would take whitespace that is content); one holding text and `{}` only formats the `{}`' code, as there and in Astro.
`prettier-plugin-svelte` (and rsvelte, which prints the same code) formats the `{}`' code there, and lays out the tags around them, which renders the same:
a printer keeping a `pre`'s markup as written but its interpolations would do so in every dialect, leaving Prettier's Vue and Angular (13 of the 10k corpus components have such a `pre`).
Such a `pre` is laid out by hand (highlighted code, a template of `<span>`s), its `{}` included: formatting only their code there mostly breaks that layout,
as a long line keeps going past the print width, so the code of each `{}` on it breaks at its delimiters and the line fits no better
(on a wide corpus, most of the files it changed); formatting the code only where it fits its line would be a rule no other `pre` has.

## svelte-whitespace-ignore-as-html

- Why: uniform-rule (a user option governs everywhere)
- Pin: `tests/fixtures/svelte/whitespace-ignore/whitespace-ignore.svelte`
- Conformance:
  - `externals/appwrite-console/account/sendVerificationEmailModal.svelte`
  - `externals/appwrite-console/alert.svelte`
  - `externals/appwrite-console/billing/alerts/limitReached.svelte`
  - `externals/appwrite-console/billing/alerts/projectsAtRisk.svelte`
  - `externals/appwrite-console/billing/estimatedTotalBox.svelte`
  - `externals/appwrite-console/billing/planComparisonBox.svelte`
  - `externals/appwrite-console/breadcrumbs.svelte`
  - `externals/appwrite-console/domains/recordTable.svelte`
  - `externals/appwrite-console/dualTimeView.svelte`
  - `externals/appwrite-console/git/connectRepoModal.svelte`
  - `externals/appwrite-console/git/deploymentSource.svelte`
  - `externals/appwrite-console/impersonation/banner.svelte`
  - `externals/appwrite-console/logs/loggingAlert.svelte`
  - `externals/appwrite-console/logs/logsRequest.svelte`
  - `externals/appwrite-console/logs/logsResponse.svelte`
  - `externals/appwrite-console/multiSelectTable.svelte`
  - `externals/appwrite-console/permissions/team.svelte`
  - `externals/appwrite-console/permissions/user.svelte`
  - `externals/appwrite-console/roles/default.svelte`
  - `externals/appwrite-console/variables/createVariableModal.svelte`
  - `externals/appwrite-console/variables/environmentVariables.svelte`
  - `externals/appwrite-console/variables/updateVariableModal.svelte`
  - `externals/plugin-svelte/block-element-with-children-no-ws.svelte`
  - `externals/plugin-svelte/block-element-with-children-ws.svelte`
  - `externals/plugin-svelte/component-ignore-whitespace.svelte`
  - `externals/plugin-svelte/component-treated-as-inline-element.svelte`
  - `externals/plugin-svelte/inline-element-content-on-own-lines.svelte`
  - `externals/plugin-svelte/inline-element-with-children-no-ws.svelte`
  - `externals/plugin-svelte/inline-element-with-children-ws.svelte`
  - `externals/plugin-svelte-printer/element-with-text-and-inline-element.svelte`

```svelte
<!-- input, `htmlWhitespaceSensitivity: "ignore"` -->
<p><ExternalLink href="https://www.buymeacoffee.com">buy</ExternalLink>!</p>
<p><a href="https://www.buymeacoffee.com">buy</a>!</p>
<div>
  Foo <Tag />

  <Tag />
</div>

<!-- ours -->
<p>
  <ExternalLink href="https://www.buymeacoffee.com">buy</ExternalLink>
  !
</p>
<p>
  <a href="https://www.buymeacoffee.com">buy</a>
  !
</p>
<div>
  Foo
  <Tag />

  <Tag />
</div>

<!-- prettier -->
<p><ExternalLink href="https://www.buymeacoffee.com">buy</ExternalLink>!</p>
<p>
  <a href="https://www.buymeacoffee.com">buy</a>
  !
</p>
<div>
  Foo <Tag />

  <Tag />
</div>
```

`htmlWhitespaceSensitivity: "ignore"` says no whitespace the compiler leaves shows (`oxc_formatter_htmlish`'s AGENTS.md "What Svelte reads"):
every element lays out as a block, a component too, as under it in HTML, Vue and Angular, where Prettier reads it so.
`prettier-plugin-svelte` takes only an HTML element (`RegularElement`) as a block there, a component staying inline (`Foo <Tag />`, `</ExternalLink>!`):
`<a>…</a>!` breaks and `<ExternalLink>…</ExternalLink>!`, written alike, does not.

## svelte-block-content-as-children

- Why: uniform-rule (same construct, same output: an element's children in HTML, Vue and Angular)
- Pin: `tests/fixtures/svelte/block-content.svelte`
- Conformance:
  - `externals/plugin-svelte/svelte-await-block-break.svelte`
  - `externals/plugin-svelte/svelte-each-block-break.svelte`
  - `externals/plugin-svelte/svelte-if-block-break.svelte`
  - `externals/plugin-svelte/svelte-key-block-break.svelte`
  - `externals/plugin-svelte-printer/await-inline.svelte`
  - `externals/plugin-svelte-printer/each-block-else-with-nested-if-inline-elseif-else.svelte`

```svelte
<!-- input -->
{#if bla}<p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>loooooooooooooooooooooooooooooong</p>{/if}
{#if a}<p><b>x</b></p>{/if}

<!-- ours -->
{#if bla}
  <p>loooooooooooooooooooooooooooooong</p>
{:else if blubb}
  <p>loooooooooooooooooooooooooooooong</p>
{/if}
{#if a}
  <p><b>x</b></p>
{/if}

<!-- prettier -->
{#if bla}<p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>
    loooooooooooooooooooooooooooooong
  </p>{/if}
{#if a}<p><b>x</b></p>{/if}
```

A block's content lays out as an element's children: Svelte trims the whitespace at its edges, as at an element's (`clean_nodes`),
so it stays on one line where the block fits, else each content goes on lines of its own, the whole block at once;
always so where a content holds nested markup, as an element's content does, or where a line break is written at its edge, which `prettier-plugin-svelte` keeps too.
`prettier-plugin-svelte` keeps an edge written glued glued, past the print width.

## svelte-html-tag-layout

- Why: uniform-rule (same construct, same output: an element's tags in HTML, Vue and Angular)
- Pin: `tests/fixtures/svelte/html-layout/html-layout.svelte`
- Conformance:
  - `externals/appwrite-console/alert.svelte`
  - `externals/appwrite-console/backupRestoreBox.svelte`
  - `externals/appwrite-console/billing/couponInput.svelte`
  - `externals/appwrite-console/billing/planComparisonBox.svelte`
  - `externals/appwrite-console/bottomModalAlert.svelte`
  - `externals/appwrite-console/collapsibleItem.svelte`
  - `externals/appwrite-console/csvExportBox.svelte`
  - `externals/appwrite-console/csvImportBox.svelte`
  - `externals/appwrite-console/drop.svelte`
  - `externals/appwrite-console/filters/content.svelte`
  - `externals/appwrite-console/filters/filtersModal.svelte`
  - `externals/appwrite-console/listItem.svelte`
  - `externals/appwrite-console/migrationBox.svelte`
  - `externals/appwrite-console/progressBarDeprecated.svelte`
  - `externals/appwrite-console/progressbar/ProgressBar.svelte`
  - `externals/appwrite-console/sidebar.svelte`
  - `externals/appwrite-console/support.svelte`
  - `externals/plugin-svelte/attribute-with-linebreaks.svelte`
  - `externals/plugin-svelte/pre-and-textarea-keep-hugging.svelte`
  - `externals/plugin-svelte/preserve-whitespace-keep-hugging.svelte`
  - `externals/plugin-svelte/scripts-styles-empty-handling.svelte`
  - `externals/plugin-svelte/scripts-styles-text-handling.svelte`
  - `externals/plugin-svelte/top-level-comments.svelte`
  - `externals/shadcn-svelte/chart/chart-tooltip.svelte`
  - `externals/shadcn-svelte/drawer/drawer-content.svelte`
  - `externals/shadcn-svelte/progress/progress.svelte`
  - `externals/shadcn-svelte/sidebar/sidebar.svelte`
  - `externals/shadcn-svelte/textarea/textarea.svelte`
  - `externals/shadcn-svelte/tooltip/tooltip-content.svelte`
  - `externals/plugin-svelte-printer/attribute-comment-without-attributes.svelte`
  - `externals/plugin-svelte-printer/attributes-long-text-with-mustache.svelte`
  - `externals/plugin-svelte-printer/empty-elements.svelte`
  - `externals/plugin-svelte-printer/empty-elements-no-newline.svelte`
  - `externals/plugin-svelte-printer/event-handler-comments.svelte`
  - `externals/plugin-svelte-printer/pre-element.svelte`
  - `externals/plugin-svelte-printer/pre-element-inside-other-element.svelte`
  - `externals/plugin-svelte-printer/prettier-ignore-style.svelte`
  - `externals/plugin-svelte-printer/s-after-style-tag.svelte`
  - `externals/plugin-svelte-printer/snippet-ts.svelte`
  - `externals/plugin-svelte-printer/toplevel-blocks.svelte`
  - `externals/plugin-svelte-printer/toplevel-blocks2.svelte`

```svelte
<!-- input -->
<script> </script>
<textarea class="w-full rounded-md border px-3 py-2 text-sm" placeholder="Write something long here">Initial text</textarea>
<span class="icon-arrow-down u-color-text-danger u-bold" aria-hidden="true"></span>

<!-- ours -->
<script></script>
<textarea
  class="w-full rounded-md border px-3 py-2 text-sm"
  placeholder="Write something long here"
>
Initial text</textarea>
<span
  class="icon-arrow-down u-color-text-danger u-bold"
  aria-hidden="true"
></span>

<!-- prettier -->
<script>
</script>
<textarea
  class="w-full rounded-md border px-3 py-2 text-sm"
  placeholder="Write something long here">Initial text</textarea
>
<span class="icon-arrow-down u-color-text-danger u-bold" aria-hidden="true"
></span>
```

```svelte
<!-- input, `bracketSameLine: true` -->
<div
  class="aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
  data-value="bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"></div>

<!-- ours -->
<div
  class="aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
  data-value="bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"></div>

<!-- prettier -->
<div
  class="aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
  data-value="bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb">
</div>
```

An element's tags lay out as Prettier lays them out in HTML, Vue and Angular:
a start tag that breaks puts each attribute on its own line, and an empty element's end tag on its own line after them (`<span⏎  class="a"⏎></span>`),
right after a `>` on the attributes' last line under `bracketSameLine`;
a whitespace-only `<script>` / `<style>` body prints empty, a `<textarea>` / `<pre>` body starting on its own line after the line HTML drops there:
the HTML parser drops it from static content, and Svelte's compiler from a `<textarea>`'s dynamic content too (`<textarea>⏎{v}</textarea>` sets `${v}`, `⏎⏎` keeps one)
and from a `<pre>`'s where the line break is all the text before the first node (`<pre>⏎{v}`).
In a `<pre>` whose first text a `{}` joins, Svelte's compiler keeps it in the text's value (`<pre>⏎a {v}</pre>` sets `⏎a ${v}`),
so there it prints as written and none is added (`tests/fixtures/svelte/pre-leading-line-break.svelte`).
`prettier-plugin-svelte` keeps the attributes on the tag name's line when it breaks only before the `>` (`<span class="a" aria-hidden="true"⏎></span>`),
keeps a line break in a whitespace-only body, glues a `<textarea>`'s body to the start tag, borrowing the end tag's `>`
(`<pre>` / `<textarea>` keep hugging as before, where sveltejs/prettier-plugin-svelte#554 freed every other element's edges),
and puts an empty element's end tag on its own line under `bracketSameLine`.
