# externals/astro-starlight/src/components/Pagination.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -6,24 +6,28 @@
 const isRtl = dir === 'rtl'
 ---
 
 <div class="pagination-links print:hidden" {dir}>
-  {prev && <a href={prev.href} rel="prev">
-    <Icon name={isRtl ? 'right-arrow' : 'left-arrow'} size="1.5rem" />
-    <span>
-      {Astro.locals.t('page.previousLink')}
-      <br />
-      <span class="link-title">{prev.label}</span>
-    </span>
-  </a>}
-  {next && <a href={next.href} rel="next">
-    <Icon name={isRtl ? 'left-arrow' : 'right-arrow'} size="1.5rem" />
-    <span>
-      {Astro.locals.t('page.nextLink')}
-      <br />
-      <span class="link-title">{next.label}</span>
-    </span>
-  </a>}
+  {prev && (
+    <a href={prev.href} rel="prev">
+      <Icon name={isRtl ? 'right-arrow' : 'left-arrow'} size="1.5rem" />
+      <span>
+        {Astro.locals.t('page.previousLink')}
+        <br />
+        <span class="link-title">{prev.label}</span>
+      </span>
+    </a>
+  )}
+  {next && (
+    <a href={next.href} rel="next">
+      <Icon name={isRtl ? 'left-arrow' : 'right-arrow'} size="1.5rem" />
+      <span>
+        {Astro.locals.t('page.nextLink')}
+        <br />
+        <span class="link-title">{next.label}</span>
+      </span>
+    </a>
+  )}
 </div>
 
 <style>
   @layer starlight.core {

`````

### Actual (oxfmt)

`````astro
---
import Icon from '../user-components/Icon.astro'

const { dir, pagination } = Astro.locals.starlightRoute
const { prev, next } = pagination
const isRtl = dir === 'rtl'
---

<div class="pagination-links print:hidden" {dir}>
  {prev && (
    <a href={prev.href} rel="prev">
      <Icon name={isRtl ? 'right-arrow' : 'left-arrow'} size="1.5rem" />
      <span>
        {Astro.locals.t('page.previousLink')}
        <br />
        <span class="link-title">{prev.label}</span>
      </span>
    </a>
  )}
  {next && (
    <a href={next.href} rel="next">
      <Icon name={isRtl ? 'left-arrow' : 'right-arrow'} size="1.5rem" />
      <span>
        {Astro.locals.t('page.nextLink')}
        <br />
        <span class="link-title">{next.label}</span>
      </span>
    </a>
  )}
</div>

<style>
  @layer starlight.core {
    .pagination-links {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(min(18rem, 100%), 1fr));
      gap: 1rem;
    }

    a {
      display: flex;
      align-items: center;
      justify-content: flex-start;
      gap: 0.5rem;
      width: 100%;
      flex-basis: calc(50% - 0.5rem);
      flex-grow: 1;
      border: 1px solid var(--sl-color-gray-5);
      border-radius: 0.5rem;
      padding: 1rem;
      text-decoration: none;
      color: var(--sl-color-gray-2);
      box-shadow: var(--sl-shadow-md);
      overflow-wrap: anywhere;
    }
    [rel='next'] {
      justify-content: end;
      text-align: end;
      flex-direction: row-reverse;
    }
    a:hover {
      border-color: var(--sl-color-gray-2);
    }

    .link-title {
      color: var(--sl-color-white);
      font-size: var(--sl-text-2xl);
      line-height: var(--sl-line-height-headings);
    }

    svg {
      flex-shrink: 0;
    }
  }
</style>

`````

### Expected (prettier)

`````astro
---
import Icon from '../user-components/Icon.astro'

const { dir, pagination } = Astro.locals.starlightRoute
const { prev, next } = pagination
const isRtl = dir === 'rtl'
---

<div class="pagination-links print:hidden" {dir}>
  {prev && <a href={prev.href} rel="prev">
    <Icon name={isRtl ? 'right-arrow' : 'left-arrow'} size="1.5rem" />
    <span>
      {Astro.locals.t('page.previousLink')}
      <br />
      <span class="link-title">{prev.label}</span>
    </span>
  </a>}
  {next && <a href={next.href} rel="next">
    <Icon name={isRtl ? 'left-arrow' : 'right-arrow'} size="1.5rem" />
    <span>
      {Astro.locals.t('page.nextLink')}
      <br />
      <span class="link-title">{next.label}</span>
    </span>
  </a>}
</div>

<style>
  @layer starlight.core {
    .pagination-links {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(min(18rem, 100%), 1fr));
      gap: 1rem;
    }

    a {
      display: flex;
      align-items: center;
      justify-content: flex-start;
      gap: 0.5rem;
      width: 100%;
      flex-basis: calc(50% - 0.5rem);
      flex-grow: 1;
      border: 1px solid var(--sl-color-gray-5);
      border-radius: 0.5rem;
      padding: 1rem;
      text-decoration: none;
      color: var(--sl-color-gray-2);
      box-shadow: var(--sl-shadow-md);
      overflow-wrap: anywhere;
    }
    [rel='next'] {
      justify-content: end;
      text-align: end;
      flex-direction: row-reverse;
    }
    a:hover {
      border-color: var(--sl-color-gray-2);
    }

    .link-title {
      color: var(--sl-color-white);
      font-size: var(--sl-text-2xl);
      line-height: var(--sl-line-height-headings);
    }

    svg {
      flex-shrink: 0;
    }
  }
</style>

`````
