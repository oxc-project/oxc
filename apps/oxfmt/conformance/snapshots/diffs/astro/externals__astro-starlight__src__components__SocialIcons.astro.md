# externals/astro-starlight/src/components/SocialIcons.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -4,16 +4,14 @@
 
 const links = config.social || []
 ---
 
-{links.length > 0 && (
-  <>
-    {links.map(({ label, href, icon }) => <a {href} rel="me" class="sl-flex">
-      <span class="sr-only">{label}</span>
-      <Icon name={icon} />
-    </a>)}
-  </>
-)}
+{links.length > 0 && <>
+  {links.map(({ label, href, icon }) => <a {href} rel="me" class="sl-flex">
+    <span class="sr-only">{label}</span>
+    <Icon name={icon} />
+  </a>)}
+</>}
 
 <style>
   @layer starlight.core {
     a {

`````

### Actual (oxfmt)

`````astro
---
import config from 'virtual:starlight/user-config'
import Icon from '../user-components/Icon.astro'

const links = config.social || []
---

{links.length > 0 && <>
  {links.map(({ label, href, icon }) => <a {href} rel="me" class="sl-flex">
    <span class="sr-only">{label}</span>
    <Icon name={icon} />
  </a>)}
</>}

<style>
  @layer starlight.core {
    a {
      color: var(--sl-color-text-accent);
      padding: 0.5em;
      margin: -0.5em;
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
import config from 'virtual:starlight/user-config'
import Icon from '../user-components/Icon.astro'

const links = config.social || []
---

{links.length > 0 && (
  <>
    {links.map(({ label, href, icon }) => <a {href} rel="me" class="sl-flex">
      <span class="sr-only">{label}</span>
      <Icon name={icon} />
    </a>)}
  </>
)}

<style>
  @layer starlight.core {
    a {
      color: var(--sl-color-text-accent);
      padding: 0.5em;
      margin: -0.5em;
    }
    a:hover {
      color: var(--sl-color-white);
    }
  }
</style>

`````
