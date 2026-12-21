# externals/astro-starlight/src/components/EditLink.astro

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
 
 const { editUrl } = Astro.locals.starlightRoute
 ---
 
-{editUrl && <a href={editUrl} class="sl-flex print:hidden">
-  <Icon name="pencil" size="1.2em" />
-  {Astro.locals.t('page.editLink')}
-</a>}
+{editUrl && (
+  <a href={editUrl} class="sl-flex print:hidden">
+    <Icon name="pencil" size="1.2em" />
+    {Astro.locals.t('page.editLink')}
+  </a>
+)}
 
 <style>
   @layer starlight.core {
     a {

`````

### Actual (oxfmt)

`````astro
---
import Icon from '../user-components/Icon.astro'

const { editUrl } = Astro.locals.starlightRoute
---

{editUrl && (
  <a href={editUrl} class="sl-flex print:hidden">
    <Icon name="pencil" size="1.2em" />
    {Astro.locals.t('page.editLink')}
  </a>
)}

<style>
  @layer starlight.core {
    a {
      gap: 0.5rem;
      align-items: center;
      text-decoration: none;
      color: var(--sl-color-gray-3);
    }
    a:hover {
      color: var(--sl-color-white);
    }
  }
</style>

`````

### Expected (prettier)

`````astro
---
import Icon from '../user-components/Icon.astro'

const { editUrl } = Astro.locals.starlightRoute
---

{editUrl && <a href={editUrl} class="sl-flex print:hidden">
  <Icon name="pencil" size="1.2em" />
  {Astro.locals.t('page.editLink')}
</a>}

<style>
  @layer starlight.core {
    a {
      gap: 0.5rem;
      align-items: center;
      text-decoration: none;
      color: var(--sl-color-gray-3);
    }
    a:hover {
      color: var(--sl-color-white);
    }
  }
</style>

`````
