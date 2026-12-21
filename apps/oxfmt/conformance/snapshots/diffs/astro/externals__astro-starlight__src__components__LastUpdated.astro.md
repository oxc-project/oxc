# externals/astro-starlight/src/components/LastUpdated.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,10 +1,12 @@
 ---
 const { lang, lastUpdated } = Astro.locals.starlightRoute
 ---
 
-{lastUpdated && <p>
-  {Astro.locals.t('page.lastUpdated')}{' '}
-  <time datetime={lastUpdated.toISOString()}>
-    {lastUpdated.toLocaleDateString(lang, { dateStyle: 'medium', timeZone: 'UTC' })}
-  </time>
-</p>}
+{lastUpdated && (
+  <p>
+    {Astro.locals.t('page.lastUpdated')}{' '}
+    <time datetime={lastUpdated.toISOString()}>
+      {lastUpdated.toLocaleDateString(lang, { dateStyle: 'medium', timeZone: 'UTC' })}
+    </time>
+  </p>
+)}

`````

### Actual (oxfmt)

`````astro
---
const { lang, lastUpdated } = Astro.locals.starlightRoute
---

{lastUpdated && (
  <p>
    {Astro.locals.t('page.lastUpdated')}{' '}
    <time datetime={lastUpdated.toISOString()}>
      {lastUpdated.toLocaleDateString(lang, { dateStyle: 'medium', timeZone: 'UTC' })}
    </time>
  </p>
)}

`````

### Expected (prettier)

`````astro
---
const { lang, lastUpdated } = Astro.locals.starlightRoute
---

{lastUpdated && <p>
  {Astro.locals.t('page.lastUpdated')}{' '}
  <time datetime={lastUpdated.toISOString()}>
    {lastUpdated.toLocaleDateString(lang, { dateStyle: 'medium', timeZone: 'UTC' })}
  </time>
</p>}

`````
