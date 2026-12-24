# externals/astro-starlight/src/components/TwoColumnContent.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,8 +1,10 @@
 <div class="lg:sl-flex">
-  {Astro.locals.starlightRoute.toc && <aside class="right-sidebar-container print:hidden">
-    <div class="right-sidebar"><slot name="right-sidebar" /></div>
-  </aside>}
+  {Astro.locals.starlightRoute.toc && (
+    <aside class="right-sidebar-container print:hidden">
+      <div class="right-sidebar"><slot name="right-sidebar" /></div>
+    </aside>
+  )}
   <div class="main-pane"><slot /></div>
 </div>
 
 <style>

`````

### Actual (oxfmt)

`````astro
<div class="lg:sl-flex">
  {Astro.locals.starlightRoute.toc && (
    <aside class="right-sidebar-container print:hidden">
      <div class="right-sidebar"><slot name="right-sidebar" /></div>
    </aside>
  )}
  <div class="main-pane"><slot /></div>
</div>

<style>
  @layer starlight.core {
    .main-pane {
      isolation: isolate;
    }

    @media (min-width: 72rem) {
      .right-sidebar-container {
        order: 2;
        position: relative;
        /* Keep the sidebar at the end of the row if it paints before the main pane is parsed. */
        margin-inline-start: auto;
        width: max(
          var(--sl-sidebar-width),
          calc(var(--sl-sidebar-width) + (100% - var(--sl-content-width) - var(--sl-sidebar-width)) / 2)
        );
      }

      .right-sidebar {
        position: fixed;
        top: 0;
        border-inline-start: 1px solid var(--sl-color-hairline);
        padding-top: var(--sl-nav-height);
        width: 100%;
        height: 100vh;
        overflow-y: auto;
        scrollbar-width: none;
      }

      .main-pane {
        width: 100%;
      }

      :global([data-has-sidebar][data-has-toc]) .main-pane {
        --sl-content-margin-inline: auto 0;

        order: 1;
        width: min(
          calc(100% - var(--sl-sidebar-width)),
          calc(var(--sl-content-width) + (100% - var(--sl-content-width) - var(--sl-sidebar-width)) / 2)
        );
      }
    }
  }
</style>

`````

### Expected (prettier)

`````astro
<div class="lg:sl-flex">
  {Astro.locals.starlightRoute.toc && <aside class="right-sidebar-container print:hidden">
    <div class="right-sidebar"><slot name="right-sidebar" /></div>
  </aside>}
  <div class="main-pane"><slot /></div>
</div>

<style>
  @layer starlight.core {
    .main-pane {
      isolation: isolate;
    }

    @media (min-width: 72rem) {
      .right-sidebar-container {
        order: 2;
        position: relative;
        /* Keep the sidebar at the end of the row if it paints before the main pane is parsed. */
        margin-inline-start: auto;
        width: max(
          var(--sl-sidebar-width),
          calc(var(--sl-sidebar-width) + (100% - var(--sl-content-width) - var(--sl-sidebar-width)) / 2)
        );
      }

      .right-sidebar {
        position: fixed;
        top: 0;
        border-inline-start: 1px solid var(--sl-color-hairline);
        padding-top: var(--sl-nav-height);
        width: 100%;
        height: 100vh;
        overflow-y: auto;
        scrollbar-width: none;
      }

      .main-pane {
        width: 100%;
      }

      :global([data-has-sidebar][data-has-toc]) .main-pane {
        --sl-content-margin-inline: auto 0;

        order: 1;
        width: min(
          calc(100% - var(--sl-sidebar-width)),
          calc(var(--sl-content-width) + (100% - var(--sl-content-width) - var(--sl-sidebar-width)) / 2)
        );
      }
    }
  }
</style>

`````
