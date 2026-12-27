# externals/astro-starlight/src/components/TableOfContents.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -3,12 +3,14 @@
 
 const { toc } = Astro.locals.starlightRoute
 ---
 
-{toc && <starlight-toc data-min-h={toc.minHeadingLevel} data-max-h={toc.maxHeadingLevel}>
-  <nav aria-labelledby="starlight__on-this-page">
-    <h2 id="starlight__on-this-page">{Astro.locals.t('tableOfContents.onThisPage')}</h2>
-    <TableOfContentsList toc={toc.items} />
-  </nav>
-</starlight-toc>}
+{toc && (
+  <starlight-toc data-min-h={toc.minHeadingLevel} data-max-h={toc.maxHeadingLevel}>
+    <nav aria-labelledby="starlight__on-this-page">
+      <h2 id="starlight__on-this-page">{Astro.locals.t('tableOfContents.onThisPage')}</h2>
+      <TableOfContentsList toc={toc.items} />
+    </nav>
+  </starlight-toc>
+)}
 
 <script src="../components-internals/TableOfContents/starlight-toc"></script>

`````

### Actual (oxfmt)

`````astro
---
import TableOfContentsList from '../components-internals/TableOfContents/TableOfContentsList.astro'

const { toc } = Astro.locals.starlightRoute
---

{toc && (
  <starlight-toc data-min-h={toc.minHeadingLevel} data-max-h={toc.maxHeadingLevel}>
    <nav aria-labelledby="starlight__on-this-page">
      <h2 id="starlight__on-this-page">{Astro.locals.t('tableOfContents.onThisPage')}</h2>
      <TableOfContentsList toc={toc.items} />
    </nav>
  </starlight-toc>
)}

<script src="../components-internals/TableOfContents/starlight-toc"></script>

`````

### Expected (prettier)

`````astro
---
import TableOfContentsList from '../components-internals/TableOfContents/TableOfContentsList.astro'

const { toc } = Astro.locals.starlightRoute
---

{toc && <starlight-toc data-min-h={toc.minHeadingLevel} data-max-h={toc.maxHeadingLevel}>
  <nav aria-labelledby="starlight__on-this-page">
    <h2 id="starlight__on-this-page">{Astro.locals.t('tableOfContents.onThisPage')}</h2>
    <TableOfContentsList toc={toc.items} />
  </nav>
</starlight-toc>}

<script src="../components-internals/TableOfContents/starlight-toc"></script>

`````
