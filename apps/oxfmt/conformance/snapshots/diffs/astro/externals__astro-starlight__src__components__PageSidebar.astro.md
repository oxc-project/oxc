# externals/astro-starlight/src/components/PageSidebar.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -2,16 +2,14 @@
 import MobileTableOfContents from 'virtual:starlight/components/MobileTableOfContents'
 import TableOfContents from 'virtual:starlight/components/TableOfContents'
 ---
 
-{Astro.locals.starlightRoute.toc && (
-  <>
-    <div class="lg:sl-hidden"><MobileTableOfContents /></div>
-    <div class="right-sidebar-panel sl-hidden lg:sl-block">
-      <div class="sl-container"><TableOfContents /></div>
-    </div>
-  </>
-)}
+{Astro.locals.starlightRoute.toc && <>
+  <div class="lg:sl-hidden"><MobileTableOfContents /></div>
+  <div class="right-sidebar-panel sl-hidden lg:sl-block">
+    <div class="sl-container"><TableOfContents /></div>
+  </div>
+</>}
 
 <style>
   @layer starlight.core {
     .right-sidebar-panel {
@@ -40,10 +38,9 @@
     @media (min-width: 72rem) {
       .sl-container {
         max-width: calc(
           (
-            (100vw - var(--sl-sidebar-width) - 2 * var(--sl-content-pad-x) - 2 * var(--sl-sidebar-pad-x)) * 0.25
-              /* MAGIC NUMBER 🥲 */
+            (100vw - var(--sl-sidebar-width) - 2 * var(--sl-content-pad-x) - 2 * var(--sl-sidebar-pad-x)) * 0.25 /* MAGIC NUMBER 🥲 */
           )
         );
       }
     }

`````

### Actual (oxfmt)

`````astro
---
import MobileTableOfContents from 'virtual:starlight/components/MobileTableOfContents'
import TableOfContents from 'virtual:starlight/components/TableOfContents'
---

{Astro.locals.starlightRoute.toc && <>
  <div class="lg:sl-hidden"><MobileTableOfContents /></div>
  <div class="right-sidebar-panel sl-hidden lg:sl-block">
    <div class="sl-container"><TableOfContents /></div>
  </div>
</>}

<style>
  @layer starlight.core {
    .right-sidebar-panel {
      padding: 1rem var(--sl-sidebar-pad-x);
    }
    .sl-container {
      width: calc(var(--sl-sidebar-width) - 2 * var(--sl-sidebar-pad-x));
    }
    .right-sidebar-panel :global(h2) {
      color: var(--sl-color-white);
      font-size: var(--sl-text-h5);
      font-weight: 600;
      line-height: var(--sl-line-height-headings);
      margin-bottom: 0.5rem;
    }
    .right-sidebar-panel :global(:where(a)) {
      display: block;
      font-size: var(--sl-text-xs);
      text-decoration: none;
      color: var(--sl-color-gray-3);
      overflow-wrap: anywhere;
    }
    .right-sidebar-panel :global(:where(a):hover) {
      color: var(--sl-color-white);
    }
    @media (min-width: 72rem) {
      .sl-container {
        max-width: calc(
          (
            (100vw - var(--sl-sidebar-width) - 2 * var(--sl-content-pad-x) - 2 * var(--sl-sidebar-pad-x)) * 0.25 /* MAGIC NUMBER 🥲 */
          )
        );
      }
    }
  }
</style>

`````

### Expected (prettier)

`````astro
---
import MobileTableOfContents from 'virtual:starlight/components/MobileTableOfContents'
import TableOfContents from 'virtual:starlight/components/TableOfContents'
---

{Astro.locals.starlightRoute.toc && (
  <>
    <div class="lg:sl-hidden"><MobileTableOfContents /></div>
    <div class="right-sidebar-panel sl-hidden lg:sl-block">
      <div class="sl-container"><TableOfContents /></div>
    </div>
  </>
)}

<style>
  @layer starlight.core {
    .right-sidebar-panel {
      padding: 1rem var(--sl-sidebar-pad-x);
    }
    .sl-container {
      width: calc(var(--sl-sidebar-width) - 2 * var(--sl-sidebar-pad-x));
    }
    .right-sidebar-panel :global(h2) {
      color: var(--sl-color-white);
      font-size: var(--sl-text-h5);
      font-weight: 600;
      line-height: var(--sl-line-height-headings);
      margin-bottom: 0.5rem;
    }
    .right-sidebar-panel :global(:where(a)) {
      display: block;
      font-size: var(--sl-text-xs);
      text-decoration: none;
      color: var(--sl-color-gray-3);
      overflow-wrap: anywhere;
    }
    .right-sidebar-panel :global(:where(a):hover) {
      color: var(--sl-color-white);
    }
    @media (min-width: 72rem) {
      .sl-container {
        max-width: calc(
          (
            (100vw - var(--sl-sidebar-width) - 2 * var(--sl-content-pad-x) - 2 * var(--sl-sidebar-pad-x)) * 0.25
              /* MAGIC NUMBER 🥲 */
          )
        );
      }
    }
  }
</style>

`````
