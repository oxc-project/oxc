# Known divergences

Admission reasons and rules: see `crates/oxc_formatter_core/FORMATTER_POLICY.md` "Known divergences".

## blank-line-in-html-block-in-container

- Why: uniform-rule (an empty line takes no indention; `oxc_formatter_core`'s FORMATTER_POLICY.md "Blank lines")
- Pin: `tests/fixtures/markdown/html-block-blank-line-in-container.md`

````markdown
<!-- input -->
- item

  <pre>
  a

  b
  </pre>

<!-- ours -->
- item

  <pre>
  a

  b
  </pre>

<!-- prettier: the blank line is `  ` (`> ` in a blockquote) -->
- item

  <pre>
  a
  
  b
  </pre>
````

A blank line of an HTML block in a list item or a blockquote takes no indentation, and the blockquote's `>` no trailing space,
as Prettier prints a blank line of an HTML comment block there.
Prettier prints an HTML block's lines with literal lines, which write the container's indentation without trimming it.

## indented-code-tab

- Why: uniform-rule (same construct, same output: space-indented code block)
- Pin: `tests/fixtures/markdown/indented-code-tab.md`
- Conformance:
  - `externals/prettier/markdown/commonmark-test-suite/snippet: example-2.md*`

````markdown
<!-- input: two spaces, a tab -->
  	foo

<!-- ours -->
    foo

<!-- prettier -->
```
foo
```
````

An indented code block is printed indented, however its 4 columns were written.
Prettier recognizes indented code from the raw text with a regex (four spaces or a tab),
so an indent written as spaces plus a tab becomes a fenced block.

## ignored-block-trailing-quote-line

- Why: uniform-rule (same construct, same output: a blockquote's trailing blank `>` line under `proseWrap: preserve`)
- Pin: `tests/fixtures/markdown/prose-wrap/ignored-block-trailing-quote-line.md`
- Conformance:
  - `externals/prettier/markdown/blockquote/ignore-code.md`

```markdown
<!-- input -->
> <!-- prettier-ignore -->
> - a   long   item
>

> next

<!-- ours -->
> <!-- prettier-ignore -->
> - a   long   item

> next

<!-- prettier, proseWrap: always -->
> <!-- prettier-ignore -->
> - a   long   item
>

> next
```

A blockquote's trailing blank `>` line is dropped, whatever `proseWrap` is.
Prettier drops it under `preserve` and `never` but prints a bare `>` under `always` when the block before it is `prettier-ignore`d.

## ordered-marker-before-indented-code

- Why: semantics
- Pin: `tests/fixtures/markdown/tab-width-4/ordered-marker-before-indented-code.md`

```markdown
<!-- input -->
>2.     foo

<!-- ours -->
> 2.     foo

<!-- prettier (the code becomes " foo") -->
> 2.      foo
```

The marker of an ordered list stays unpadded when an item starts with indented code:
the content column is the marker plus one space, so any padding lands inside the code
(the rule indented code in a list item follows, applied to the marker).
Prettier pads it when the code starts at a tab stop in the source, which `>2.     foo` does only because of the `>`.

## list-item-starting-with-list

- Why: semantics
- Pin: `tests/fixtures/markdown/tab-width-4/list-item-starting-with-list.md`

```markdown
<!-- input (tabWidth: 4) -->
1. - a

   <div>

***

- -    a

      code

<!-- ours -->
1.  - a

    <div>

---

-   -    a

        code

<!-- prettier (the html leaves the list, the code becomes a paragraph) -->
1.  - a

   <div>

---

-   -    a

      code
```

The spaces that move an item's first list towards `tabWidth` belong to the marker on the next parse,
so the item's other children are printed as far in as that list.
Prettier moves the list alone, and prints an HTML or indented code block after it where it would be without those spaces.

## list-html-block-alignment

- Why: semantics
- Pin: `tests/fixtures/markdown/tab-width-4/list-html-block-alignment.md`

```markdown
<!-- input -->
- [ ] a

  <textarea>

<!-- ours -->
- [ ] a

  <textarea>

<!-- prettier (the html leaves the list) -->
- [ ] a

<textarea>
```

An HTML block after a task item's paragraph keeps the item's content column, as indented code does.
Prettier drops the alignment when the html starts at another column than the paragraph (the checkbox counts for its printer, not for the parser), which moves the block out of the item.

## html-block-trailing-newline

- Why: invariant
- Pin: `tests/fixtures/markdown/html-block-trailing-newline.md`

```markdown
<!-- input -->
- > <script>
  > a
- b

<!-- ours -->
- > <script>
  > a
- b

<!-- prettier (one more `> ` line per pass) -->
- > <script>
  > a
  >
- b
```

An HTML block closed by its container's end carries that line ending as content (micromark's `trailing_newline`); it is not printed.
Prettier prints it as a blank line of the blockquote, and inside a list item that line is not a fixpoint: every pass adds another.

## lazy-html-block

- Why: semantics
- Pin: `tests/fixtures/markdown/lazy-html-block.md`

```markdown
<!-- input -->
> a
<a>
> c

<!-- ours -->
> a
>
> <a>
> c

<!-- prettier (the html becomes paragraph text) -->
> a
> <a>
> c
```

A complete type 7 tag on a lazy line opens an HTML block inside the container (micromark's rule, oxc-markdown-parser DIVERGENCES.md),
though no type 7 block can interrupt a paragraph on a regular line.
Printed with the container's prefix the line is no longer lazy, so a blank line keeps the block apart;
Prettier prints it adjacent, and the next parse reads it as part of the paragraph.

In a tight list item the line stays lazy, and the block's other lines keep the item's content column:

```markdown
<!-- input, ours -->
- a
<a>
    b

<!-- prettier (the html loses the 2 columns before `b`) -->
- a
<a>
  b
```

## list-marker-after-ignored-list

- Why: semantics
- Pin: `tests/fixtures/markdown/list-marker-after-ignored-list.md`

```markdown
<!-- input -->
<!-- prettier-ignore -->
*   kept   as   written

- formatted

<!-- ours -->
<!-- prettier-ignore -->
*   kept   as   written

- formatted

<!-- prettier -->
<!-- prettier-ignore -->
*   kept   as   written

* formatted
```

Adjacent lists alternate markers so they stay two lists. A list kept verbatim by `prettier-ignore` shows its own marker, so the list after it takes the other one;
Prettier alternates from the marker it would have printed (`-`), prints `*` next to the verbatim `*` list, and the two merge into one list on the next parse.

## container-directive

- Why: semantics
- Pin: `tests/fixtures/markdown/prose-wrap/container-directive.md`

```markdown
<!-- input -->
:::warning
Some **text** that is
long.
:::

<!-- ours, proseWrap always -->
:::warning
Some **text** that is long.
:::

<!-- prettier, proseWrap always -->
:::warning Some **text** that is long. :::
```

A `:::` container directive (VitePress, Docusaurus, remark-directive, Pandoc) is a block:
its fence lines are printed as written and only its children are formatted.
The parser opens one on any name-like fence line (`:::name[label]{attrs}`, `::: tip Title`, `::: {.class}`; parser DIVERGENCES.md).

Prettier has no directive construct (#19662 would add micromark's grammar only), so under `always` / `never` the fences are words of the paragraph and wrapping merges them into the text, which breaks the container for every dialect that reads it.

An opener interrupts a paragraph (as in micromark's directive extension and markdown-it-container),
so like any block it is printed after a blank line, under `preserve` too; Prettier keeps it on the paragraph's next line.

A fence left open inside a directive closes at the directive's closer (as in micromark's directive extension and markdown-it-container),
so the closing fence is printed explicitly: a reader without directives (CommonMark, GitHub) reads the open fence on to the next closing run, and sees the output's tree change.

## line-shapes

- Why: semantics
- Pin: `tests/fixtures/markdown/prose-wrap/line-shapes.md`
- Conformance:
  - `externals/prettier/markdown/blockquote/notext-end.md`

```markdown
<!-- input -->
> [!NOTE]
> `DOOM`

<!-- ours, proseWrap always -->
> [!NOTE]
> `DOOM`

<!-- prettier, proseWrap always -->
> [!NOTE] `DOOM`
```

A paragraph line starting with `<<<` (VitePress snippet import), a component tag (`<Badge />`, `<my-element>`),
a stray `:::`, or `[!` as the first line of a blockquote (GitHub / Obsidian alert marker) keeps its line boundaries and is never re-wrapped (AGENTS.md "Dialects").
Prettier joins and wraps them like any word: the alert above loses its marker line (GitHub needs `[!NOTE]` alone on it),
a wrapped `<<<` line loses its `[title]`, and a component tag wrapped to column 0 opens an HTML block in MDX / VitePress.

## definition-shaped-first-line

- Why: semantics
- Pin: `tests/fixtures/markdown/prose-wrap/definition-shaped-first-line.md`

```markdown
<!-- input -->
[core]: https://example.com/a/very/long/path/that/fills/most/xxxxxxxxxxxxxxxxxxxxxxxx then more

<!-- ours, proseWrap always -->
[core]: https://example.com/a/very/long/path/that/fills/most/xxxxxxxxxxxxxxxxxxxxxxxx then more

<!-- prettier, proseWrap always (a definition and a paragraph) -->
[core]:
https://example.com/a/very/long/path/that/fills/most/xxxxxxxxxxxxxxxxxxxxxxxx
then more
```

A paragraph's first line shaped like a definition (`[label]: dest text`) is a paragraph only because of what follows the destination on the line,
so it keeps its line boundaries and is never re-wrapped, under every `proseWrap`.
Prettier wraps it like any line: a break right after the destination makes it a definition on the next parse.

## wrapped-block-starts

- Why: semantics (prettier/prettier#13634, prettier/prettier#19112, prettier/prettier#19847)
- Pin: `tests/fixtures/markdown/prose-wrap/wrapped-block-starts.md`

```markdown
<!-- input, proseWrap always -->
Some words that push the tag to the edge of the line so the html block <div>x</div> lands first.

<!-- ours -->
Some words that push the tag to the edge of the line so the html
block <div>x</div> lands first.

<!-- prettier -->
Some words that push the tag to the edge of the line so the html block
<div>x</div> lands first.
```

A line break is never inserted before a word that would open a block at a line start.
The parser's `lexical::line_start` decides, asked about the line the wrap would produce
(`- x` interrupts a paragraph, an empty `-` does not; `*** x` is text, `***` alone is a break).
Prettier tests a regex of list markers, `#`s and `>` only, so a wrapped `<div>`, `<!--`, `***`, `---`, fence,
`|` row or `[^x]:` opens a block on the next parse.

A kept line break (`proseWrap: preserve`) is dropped by the same rule when its next line only stays text by its indentation,
which a paragraph does not keep: `| x | y |` over an 8-space `|---|---|` prints as one line,
Prettier's `|---|---|` at column 0 is a table on the next parse (prettier/prettier#19847).
A delimiter row only counts under a header with as many cells (`lexical::table_delimiter_activates`, asked about the line above):
under another one it opens nothing and the kept break before it stays.
A break that cannot be dropped (a hard break, or a line shape on either side of it) keeps the line as text behind four spaces instead:
indented code cannot interrupt a paragraph (the pin's math span after a hard break).
Prettier drops the break before `- item`, `# heading` and `> quote` itself, and before `1000000000.` too,
which its regex takes for a list marker (a marker has at most 9 digits).

## stray-delimiters

- Why: semantics (prettier/prettier#6035, prettier/prettier#17303, prettier/prettier#17353)
- Pin: `tests/fixtures/markdown/prose-wrap/stray-delimiters.md`
- Conformance:
  - `externals/prettier/markdown/commonmark-test-suite/snippet: example-412.md*`

```markdown
<!-- input -->
A stray ` backtick and then ``code``.

<!-- ours -->
A stray ` backtick and then ``code``.

<!-- prettier -->
A stray ` backtick and then `code`.
```

A code span keeps a longer fence when a literal backtick run of the shorter length precedes it;
Prettier picks the shortest fence from the content alone, so its output pairs with the stray run and moves the span.

Emphasis markers are normalized (`__` to `**`, `_` / `*` by their neighbors) only when the printed text
still forms the same nodes: the parser's own resolver (`oxc_markdown_parser::attention::pairs`) is run on
the runs of the text about to be printed, and on a mismatch the paragraph is printed with its markers
as written (`**a ***b*** c**` stays: `**a _**b**_ c**` reads differently, prettier/prettier#20048).
Prettier always normalizes.

A `*` / `_` run inside emphasis that could pair is escaped character by character
(`\*\*\*`; Prettier's single backslash leaves `**`, which still pairs: `example-412.md`).
Found by `tests/invariants.rs`, the fuzzed `parse(format(x)) ≅ parse(x)` check.

## verbatim-inline-continuation

- Why: semantics (prettier/prettier#19116)
- Pin: `tests/fixtures/markdown/verbatim-inline-continuation.md`

```markdown
<!-- input -->
- [ ] a `x
      y` b

- [ ] c <!-- one
      two -->

<!-- ours -->
- [ ] a `x
      y` b

- [ ] c <!-- one
      two -->

<!-- prettier -->
- [ ] a `x
    y` b

- [ ] c <!-- one
          two -->
```

A continuation line of a verbatim inline node (code span, inline HTML, math span, image alt, link title)
resumes at the container's content column, the only indentation the parser strips;
whatever whitespace follows is the node's content and is printed as is.
Prettier prints code span lines from column 0 and the others from its own alignment (a task item's checkbox counts there, not for the parser),
so the content of `` `x y` `` loses two spaces per pass and an HTML comment gains four.
With no whitespace past the container's column the same column-0 line is a lazy continuation and reads the same,
so there the difference is layout only (most real-world cases).

## wiki-link-code-span

- Why: semantics
- Pin: `tests/fixtures/markdown/prose-wrap/wiki-link-code-span.md`

```markdown
<!-- input, proseWrap always -->
See [[the `first
second` note]] for details.

<!-- ours -->
See [[the `first
second` note]] for details.

<!-- prettier -->
See [[the `first second` note]] for details.
```

In a paragraph printed as written for wiki link risk (Prettier's `riskyParagraphPositions`, `[[` ... `]]`),
a code span keeps its line break too; Prettier joins it, and the one-line `[[...]]` is a wiki link on the next parse.

## leading-dashes-paragraph

- Why: semantics
- Pin: `tests/fixtures/markdown/leading-dashes-paragraph.md`

```markdown
<!-- input -->

---:::a
text
---[x]: /u

<!-- ours -->
\---:::a
text
---[x]: /u

<!-- prettier -->
---:::a
text
---[x]: /u
```

A document whose first block is a paragraph (or setext heading) starting with `---` / `+++` gets that
delimiter escaped when a later line could close it as front matter (a line starting with the delimiter,
or a thematic break, which prints `---`): the next parse (Prettier's and ours) would read the block as front matter.
Prettier prints it as written (the leading blank line that kept it out of front matter is dropped).

## cj-line-break

- Why: uniform-rule (whitespace keeps its kind only between two CJ characters; prettier/prettier#16805, prettier/prettier#20143)
- Pin: `tests/fixtures/markdown/prose-wrap/cj-line-break.md`
- Conformance:
  - `externals/prettier/markdown/splitCjkText/symbolSpaceNewLine.md`
  - `externals/prettier/markdown/splitCjkText/cjkMixed.md`

```markdown
<!-- input, proseWrap always -->
日本語の文章は
改行しても
そのままです。

中文！
한국어

見て http://x.y2.
。次

<!-- ours -->
日本語の文章は
改行しても
そのままです。

中文！ 한국어

見て http://x.y2. 。次

<!-- prettier -->
日本語の文章は
改行しても
そのままです。

中文！
한국어

見て http://x.y2.
。次
```

A line break between two Chinese / Japanese characters (letters or CJK punctuation) is kept under every `proseWrap`, and a space there never becomes one:
Firefox 159 drops such a break and Chrome 138 renders a space.
Next to one only, every browser renders a space, so a break there is whitespace like any other and re-wraps under `always` / `never`, as in DIVERGENCES.md#cj-adjacent-space-wraps.

- Prettier keeps every break next to a CJ character under every `proseWrap` (#20143)
- Prettier 4 is to treat a break next to one only as a space, as here (#16805)

## cj-adjacent-space-wraps

- Why: uniform-rule (whitespace keeps its kind only between two CJ characters; prettier/prettier#16805)
- Pin: `tests/fixtures/markdown/prose-wrap/cjk.md`
- Conformance:
  - `externals/prettier/markdown/splitCjkText/chinese-japanese.md`
  - `externals/prettier/markdown/splitCjkText/space.md`

```markdown
<!-- input, proseWrap always, printWidth 80 -->
漢字と English の間に空白を置く文書では、その空白で折り返せますが、漢字 と 漢字 の間の空白では折り返さずに一行のまま続きます。

<!-- ours -->
漢字と English
の間に空白を置く文書では、その空白で折り返せますが、漢字 と 漢字 の間の空白では折り返さずに一行のまま続きます。

<!-- prettier -->
漢字と English の間に空白を置く文書では、その空白で折り返せますが、漢字 と 漢字 の間の空白では折り返さずに一行のまま続きます。
```

Under `proseWrap: always`, a space next to one Chinese / Japanese character only may wrap, as between Latin words (DIVERGENCES.md#cj-line-break).
The rule applies in HTML too (crates/oxc_formatter_htmlish/DIVERGENCES.md#cj-whitespace), and Prettier itself wraps a space between a Korean and a CJ letter.

## wiki-link-risk-link-text

- Why: semantics
- Pin: `tests/fixtures/markdown/prose-wrap/wiki-link-risk-link-text.md`

```markdown
<!-- input -->
[[a], b]] [*y*-b](#c)

<!-- ours -->
[[a], b]] [_y_-b](#c)

<!-- prettier -->
[[a], b]] [_y_

-b](#c)
```

In a paragraph printed as written for wiki link risk (`[[` ... `]]`), Prettier splits an inline link's text
after an emphasis followed by `-` into two paragraphs, which breaks the link (d3's READMEs).
Ours keeps the line.

## setext-heading-wrap

- Why: uniform-rule (same construct, same output: a paragraph)
- Pin: `tests/fixtures/markdown/prose-wrap/setext-heading-wrap.md`

```markdown
<!-- input, proseWrap always -->
Some heading words that run on and then [a link](https://example.com/a/rather/long/path/to/somewhere) end
===

<!-- ours -->
Some heading words that run on and then
[a link](https://example.com/a/rather/long/path/to/somewhere) end
===

<!-- prettier -->
Some heading words that run on and then [a link](https://example.com/a/rather/long/path/to/somewhere)
end
===
```

A setext heading's content wraps like a paragraph's, which Prettier breaks before the link.
Prettier makes setext headings breakable but prints their children without the paragraph's `flattenFill`:
each sentence is its own fill, so the whitespace before a link, emphasis or code span ends a fill and never breaks.

## hard-break-next-line-width

- Why: uniform-rule (same construct, same output: a setext heading; prettier/prettier#20723, prettier/prettier#20724)
- Pin: `tests/fixtures/markdown/prose-wrap/hard-break-next-line.md`
- Conformance:
  - `externals/prettier/markdown/break/wrap.md`

```markdown
<!-- input, proseWrap always, printWidth 80 -->
[Lorem ipsum dolor sit amet consectetur](https://example.com/some/long/path?name=foo)\
This is the new line.

<!-- ours -->
[Lorem ipsum dolor sit amet consectetur](https://example.com/some/long/path?name=foo)\
This is the new line.

<!-- prettier -->
[Lorem ipsum dolor sit amet consectetur](https://example.com/some/long/path?name=foo)\
This
is the new line.
```

The line after a hard break (two spaces or `\`) is measured from its own start, as Prettier does in a setext heading.
In a paragraph, Prettier measures the break's line and the first word after it as one fill item,
so it breaks after that word when the line before the break overflows, and keeps two words that do not fit when it does not.
Prettier `main` fixed it (#20724).

## nul-character

- Why: semantics
- Pin: `tests/fixtures/markdown/nul-character.md`

```markdown
<!-- input (␀ is U+0000) -->
`c␀d`

<!-- ours -->
`c␀d`

<!-- prettier -->
`c�d`
```

A NUL stays as written, in code spans and code blocks too.
CommonMark replaces it with U+FFFD for security when rendering;
Prettier prints the decoded value of code, so the replacement lands in the source, while plain text keeps its NUL (a raw slice).
Ours prints every node as written, the next parse replaces it again.

## fence-info-backtick

- Why: semantics
- Pin: `tests/fixtures/markdown/fence-info-backtick.md`

````markdown
<!-- input -->
~~~sh `x`
a
~~~

<!-- ours -->
~~~sh `x`
a
~~~

<!-- prettier -->
```sh `x`
a
```
````

A fenced code block whose info string has a backtick keeps its `~~~` fence; any other fence is printed with backticks.
A backtick fence cannot have a backtick in its info string (CommonMark),
so Prettier's opener is a paragraph on the next parse and its closer opens a code block that runs to the end of the document.

A character reference counts too (`&#x60;`): it is printed decoded.
A part that the next parse would decode further prints as written (`fence-info-escape.md`: `a\\[b`, `&amp;lt;`).

## math-fence

- Why: semantics
- Pin: `tests/fixtures/markdown/math-fence.md`

```markdown
<!-- input -->
$$$
a
$$
b
$$$

<!-- ours -->
$$$
a
$$
b
$$$

<!-- prettier -->
$$
a
$$
b
$$
```

A math block whose content has a line that would close a `$$` fence gets a longer one; any other fence is `$$`.
Prettier's `$$` is closed by the content's line on the next parse, and its closer opens a block that runs to the end of the document.

## reference-label-as-written

- Why: semantics (prettier/prettier#20608, prettier/prettier#20864)
- Pin: `tests/fixtures/markdown/reference-label.md`

```markdown
<!-- input -->
See [a&amp;b].

[a&amp;b]: https://example.com/

<!-- ours -->
See [a&amp;b].

[a&amp;b]: https://example.com/

<!-- prettier -->
See [a&amp;b].

[a&b]: https://example.com/
```

A reference label prints as written, only its whitespace is collapsed.
CommonMark matches labels by their source text, character references and escapes included.
Prettier decodes the label of a definition and of a full reference, but keeps a collapsed or shortcut link's text as written,
so that link no longer finds its definition and becomes text.

## footnote-kept-line-break

- Why: semantics
- Pin: `tests/fixtures/markdown/prose-wrap/footnote-kept-line-break.md`

```markdown
<!-- input -->
[^1]: a b\
=

<!-- ours (every proseWrap) -->
[^1]:
    a b\
        =

<!-- prettier, preserve (a setext heading on the next parse) -->
[^1]:
    a b\
    =

<!-- prettier, never -->
[^1]: a b\
=
```

A footnote's single paragraph follows the marker only when it prints as one line, under every `proseWrap`:
`always` also breaks it for the width, the other modes only for a line break the paragraph keeps.
Prettier asks `preserve` whether the source is one line, and its block form above moves the lazy `=` into the footnote,
where it underlines the paragraph.
Its `never` keeps the marker line whatever the paragraph holds (admissible here); ours follows the same rule as the other modes.

## definition-multiline-title-width

- Why: cost
- Pin: `tests/fixtures/markdown/prose-wrap/definition-multiline-title-width.md`
- Drop when: the core printer can measure a multi-line `Text` as a whole, the way Prettier measures a string

```markdown
<!-- input (proseWrap: always) -->
[label]: https://example.com/a/b "ttttttttttttttttttttttttttt
second line of the title that is long enough"

<!-- ours -->
[label]: https://example.com/a/b "ttttttttttttttttttttttttttt
second line of the title that is long enough"

<!-- prettier -->
[label]:
  https://example.com/a/b
  "ttttttttttttttttttttttttttt
second line of the title that is long enough"
```

Under `proseWrap: always`, a definition that does not fit on one line puts its destination and title on lines of their own.
With a multi-line title, ours measures only up to the title's first line break, as the core printer does for any multi-line `Text` (`oxc_formatter_core`'s FORMATTER_POLICY.md "Text width");
Prettier measures the title as one string, the widths of all its lines summed, so the definition breaks even when every line fits.
Layout-only, and only for a multi-line definition title under `always`.
Matching it fully needs a core `TextWidth` mode for a whole-string measure, as markdown does not know the definition's start column when building the IR.
Summing the widths from column 0 and expanding the group where they overflow would match a top-level definition, not yet done here:
`oxc_formatter_htmlish` does so for Angular's block parameters (crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-multiline-as-written-width).

## footnote-astral-label

- Why: uniform-rule (same construct, same output: `[^é]: 1) x`)
- Pin: `tests/fixtures/markdown/footnote-astral-label.md`

```markdown
<!-- input -->
[^😀]: 1. x

[^🎉]:1. x

<!-- ours -->
[^😀]: 1. x

[^🎉]: 1.  x

<!-- prettier -->
[^😀]: 1.  x

[^🎉]: 1. x
```

An ordered list whose content starts at a tab stop in the source is kept aligned, with more spaces after the marker.
Ours counts that column in characters, as the parser counts them for a tab; Prettier in UTF-16 code units, where an emoji is 2 and `é` is 1.
It is a position in the source, not the width of printed text (`oxc_formatter_core`'s FORMATTER_POLICY.md "Text width").
