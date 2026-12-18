# externals/plugin-svelte-printer/nested-destructuring.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,7 +1,15 @@
 {#await thePromise}
   <p>loading...</p>
 {:then { data: [theValue] }}
   <p>the value is {theValue}</p>
-{:catch { data: [{ data: [theError] }] }}
+{:catch
+  {
+    data: [
+      {
+        data: [theError],
+      },
+    ],
+  }
+}
   <p>oh no! {theError.message}</p>
 {/await}

`````

### Actual (oxfmt)

`````svelte
{#await thePromise}
  <p>loading...</p>
{:then { data: [theValue] }}
  <p>the value is {theValue}</p>
{:catch
  {
    data: [
      {
        data: [theError],
      },
    ],
  }
}
  <p>oh no! {theError.message}</p>
{/await}

`````

### Expected (prettier)

`````svelte
{#await thePromise}
  <p>loading...</p>
{:then { data: [theValue] }}
  <p>the value is {theValue}</p>
{:catch { data: [{ data: [theError] }] }}
  <p>oh no! {theError.message}</p>
{/await}

`````

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,7 +1,15 @@
 {#await thePromise}
   <p>loading...</p>
 {:then { data: [theValue] }}
   <p>the value is {theValue}</p>
-{:catch { data: [{ data: [theError] }] }}
+{:catch
+  {
+    data: [
+      {
+        data: [theError],
+      },
+    ],
+  }
+}
   <p>oh no! {theError.message}</p>
 {/await}

`````

### Actual (oxfmt)

`````svelte
{#await thePromise}
  <p>loading...</p>
{:then { data: [theValue] }}
  <p>the value is {theValue}</p>
{:catch
  {
    data: [
      {
        data: [theError],
      },
    ],
  }
}
  <p>oh no! {theError.message}</p>
{/await}

`````

### Expected (prettier)

`````svelte
{#await thePromise}
  <p>loading...</p>
{:then { data: [theValue] }}
  <p>the value is {theValue}</p>
{:catch { data: [{ data: [theError] }] }}
  <p>oh no! {theError.message}</p>
{/await}

`````
