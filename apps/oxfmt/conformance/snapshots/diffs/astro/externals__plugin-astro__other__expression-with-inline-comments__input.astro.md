# externals/plugin-astro/other/expression-with-inline-comments/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,13 +1,15 @@
 {
   // For best cross-browser support of sticky or fixed elements, they must not be nested
   // inside elements that hide any overflow axis. The article content hides `overflow-x`,
   // so we must place the mobile TOC here.
-  headers && <nav class="mobile-toc">
-    <TableOfContents
-      client:media="(max-width: 72em)"
-      {headers}
-      labels={{ onThisPage: t('rightSidebar.onThisPage'), overview: t('rightSidebar.overview') }}
-      isMobile={true}
-    />
-  </nav>
+  headers && (
+    <nav class="mobile-toc">
+      <TableOfContents
+        client:media="(max-width: 72em)"
+        {headers}
+        labels={{ onThisPage: t('rightSidebar.onThisPage'), overview: t('rightSidebar.overview') }}
+        isMobile={true}
+      />
+    </nav>
+  )
 }

`````

### Actual (oxfmt)

`````astro
{
  // For best cross-browser support of sticky or fixed elements, they must not be nested
  // inside elements that hide any overflow axis. The article content hides `overflow-x`,
  // so we must place the mobile TOC here.
  headers && (
    <nav class="mobile-toc">
      <TableOfContents
        client:media="(max-width: 72em)"
        {headers}
        labels={{ onThisPage: t('rightSidebar.onThisPage'), overview: t('rightSidebar.overview') }}
        isMobile={true}
      />
    </nav>
  )
}

`````

### Expected (prettier)

`````astro
{
  // For best cross-browser support of sticky or fixed elements, they must not be nested
  // inside elements that hide any overflow axis. The article content hides `overflow-x`,
  // so we must place the mobile TOC here.
  headers && <nav class="mobile-toc">
    <TableOfContents
      client:media="(max-width: 72em)"
      {headers}
      labels={{ onThisPage: t('rightSidebar.onThisPage'), overview: t('rightSidebar.overview') }}
      isMobile={true}
    />
  </nav>
}

`````
