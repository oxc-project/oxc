# externals/astro-starlight/src/components/AnchorHeading.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -42,9 +42,13 @@
 {/* The spacing in this component is a little awkward to ensure whitespace matches what the rehype plugin produces. */}
 <div class={`sl-heading-wrapper level-h${level}`}>
   <HeadingElement {id} {...attrs} set:html={headingHTML} /><a class="sl-anchor-link" href={`#${id}`}
     ><span aria-hidden="true" class="sl-anchor-icon"
-      ><svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" set:html={headingLinkIconSvgChildrenHtml}
-    /></span
+      ><svg
+        width="16"
+        height="16"
+        viewBox="0 0 24 24"
+        fill="currentColor"
+        set:html={headingLinkIconSvgChildrenHtml} /></span
     ><span class="sr-only" data-pagefind-ignore="" set:text={accessibleLabel}
   /></a>
 </div>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'
import { transform } from 'ultrahtml'
import sanitize from 'ultrahtml/transformers/sanitize'
// These styles are included globally by default, but can be removed when `markdown.headingLinks` is
// set to `false`. We import them here to ensure they are included if the component is used with the
// global Markdown option disabled.
import '../style/anchor-links.css'
import { AstroError } from 'astro/errors'
import { headingLinkIconSvgChildrenHtml } from '../integrations/markdown-icon'

const headingLevels = [1, 2, 3, 4, 5, 6, '1', '2', '3', '4', '5', '6'] as const
interface Props extends HTMLAttributes<'h1'> {
  level: 1 | 2 | 3 | 4 | 5 | 6 | `${1 | 2 | 3 | 4 | 5 | 6}`
  id: string
}

const { level, id, ...attrs } = Astro.props

if (!id) {
  throw new AstroError(
    'Missing `id` attribute passed to `<AnchorHeading>` component',
    `The \`<AnchorHeading>\` component requires an \`id\` attribute, but received \`${typeof id === 'string' ? '""' : id}\`.`,
  )
}
if (!headingLevels.includes(level)) {
  throw new AstroError(
    'Invalid `level` attribute passed to `<AnchorHeading>` component',
    `The \`<AnchorHeading>\` component expects a \`level\` attribute of \`1 | 2 | 3 | 4 | 5 | 6\`, but received \`${level}\`.`,
  )
}

const HeadingElement = `h${level}` as const
const headingHTML = await Astro.slots.render('default')
const headingString = await transform(headingHTML, [sanitize({ unblockElements: [] })])
const accessibleLabel = Astro.locals.t('heading.anchorLabel', {
  title: headingString,
  interpolation: { escapeValue: false },
})
---

{/* The spacing in this component is a little awkward to ensure whitespace matches what the rehype plugin produces. */}
<div class={`sl-heading-wrapper level-h${level}`}>
  <HeadingElement {id} {...attrs} set:html={headingHTML} /><a class="sl-anchor-link" href={`#${id}`}
    ><span aria-hidden="true" class="sl-anchor-icon"
      ><svg
        width="16"
        height="16"
        viewBox="0 0 24 24"
        fill="currentColor"
        set:html={headingLinkIconSvgChildrenHtml} /></span
    ><span class="sr-only" data-pagefind-ignore="" set:text={accessibleLabel}
  /></a>
</div>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'
import { transform } from 'ultrahtml'
import sanitize from 'ultrahtml/transformers/sanitize'
// These styles are included globally by default, but can be removed when `markdown.headingLinks` is
// set to `false`. We import them here to ensure they are included if the component is used with the
// global Markdown option disabled.
import '../style/anchor-links.css'
import { AstroError } from 'astro/errors'
import { headingLinkIconSvgChildrenHtml } from '../integrations/markdown-icon'

const headingLevels = [1, 2, 3, 4, 5, 6, '1', '2', '3', '4', '5', '6'] as const
interface Props extends HTMLAttributes<'h1'> {
  level: 1 | 2 | 3 | 4 | 5 | 6 | `${1 | 2 | 3 | 4 | 5 | 6}`
  id: string
}

const { level, id, ...attrs } = Astro.props

if (!id) {
  throw new AstroError(
    'Missing `id` attribute passed to `<AnchorHeading>` component',
    `The \`<AnchorHeading>\` component requires an \`id\` attribute, but received \`${typeof id === 'string' ? '""' : id}\`.`,
  )
}
if (!headingLevels.includes(level)) {
  throw new AstroError(
    'Invalid `level` attribute passed to `<AnchorHeading>` component',
    `The \`<AnchorHeading>\` component expects a \`level\` attribute of \`1 | 2 | 3 | 4 | 5 | 6\`, but received \`${level}\`.`,
  )
}

const HeadingElement = `h${level}` as const
const headingHTML = await Astro.slots.render('default')
const headingString = await transform(headingHTML, [sanitize({ unblockElements: [] })])
const accessibleLabel = Astro.locals.t('heading.anchorLabel', {
  title: headingString,
  interpolation: { escapeValue: false },
})
---

{/* The spacing in this component is a little awkward to ensure whitespace matches what the rehype plugin produces. */}
<div class={`sl-heading-wrapper level-h${level}`}>
  <HeadingElement {id} {...attrs} set:html={headingHTML} /><a class="sl-anchor-link" href={`#${id}`}
    ><span aria-hidden="true" class="sl-anchor-icon"
      ><svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" set:html={headingLinkIconSvgChildrenHtml}
    /></span
    ><span class="sr-only" data-pagefind-ignore="" set:text={accessibleLabel}
  /></a>
</div>

`````
