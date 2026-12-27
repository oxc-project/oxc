# externals/plugin-svelte/svelte-await-block-break.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,7 +1,11 @@
-{#await bla}<p>loooooooooooooooooooooong</p>{:then blubb}<p>
-    loooooooooooooooooooooong
-  </p>{:catch}<p>loooooooooooooooooooooong</p>{/await}
+{#await bla}
+  <p>loooooooooooooooooooooong</p>
+{:then blubb}
+  <p>loooooooooooooooooooooong</p>
+{:catch}
+  <p>loooooooooooooooooooooong</p>
+{/await}
 
 {#await bla}
   <p>loooooooooooooooooooooong</p>
 {:then blubb}
@@ -9,12 +13,18 @@
 {:catch}
   <p>loooooooooooooooooooooong</p>
 {/await}
 
-{#await bla}<p>loooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooong</p>{:then blubb}<p>loooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooong</p>{:catch}<p>loooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooong</p>{/await}
+{#await bla}
+  <p>loooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooong</p>
+{:then blubb}
+  <p>loooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooong</p>
+{:catch}
+  <p>loooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooong</p>
+{/await}
 
 {#await bla then blubb}
   <p>loooooooooooooooooooooong</p>
 {:catch}

`````

### Actual (oxfmt)

`````svelte
{#await bla}
  <p>loooooooooooooooooooooong</p>
{:then blubb}
  <p>loooooooooooooooooooooong</p>
{:catch}
  <p>loooooooooooooooooooooong</p>
{/await}

{#await bla}
  <p>loooooooooooooooooooooong</p>
{:then blubb}
  <p>loooooooooooooooooooooong</p>
{:catch}
  <p>loooooooooooooooooooooong</p>
{/await}

{#await bla}
  <p>loooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooong</p>
{:then blubb}
  <p>loooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooong</p>
{:catch}
  <p>loooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooong</p>
{/await}

{#await bla then blubb}
  <p>loooooooooooooooooooooong</p>
{:catch}
  <p>loooooooooooooooooooooong</p>
{/await}

`````

### Expected (prettier)

`````svelte
{#await bla}<p>loooooooooooooooooooooong</p>{:then blubb}<p>
    loooooooooooooooooooooong
  </p>{:catch}<p>loooooooooooooooooooooong</p>{/await}

{#await bla}
  <p>loooooooooooooooooooooong</p>
{:then blubb}
  <p>loooooooooooooooooooooong</p>
{:catch}
  <p>loooooooooooooooooooooong</p>
{/await}

{#await bla}<p>loooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooong</p>{:then blubb}<p>loooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooong</p>{:catch}<p>loooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooong</p>{/await}

{#await bla then blubb}
  <p>loooooooooooooooooooooong</p>
{:catch}
  <p>loooooooooooooooooooooong</p>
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
@@ -1,7 +1,11 @@
-{#await bla}<p>loooooooooooooooooooooong</p>{:then blubb}<p>loooooooooooooooooooooong</p>{:catch}<p>
-    loooooooooooooooooooooong
-  </p>{/await}
+{#await bla}
+  <p>loooooooooooooooooooooong</p>
+{:then blubb}
+  <p>loooooooooooooooooooooong</p>
+{:catch}
+  <p>loooooooooooooooooooooong</p>
+{/await}
 
 {#await bla}
   <p>loooooooooooooooooooooong</p>
 {:then blubb}
@@ -9,10 +13,16 @@
 {:catch}
   <p>loooooooooooooooooooooong</p>
 {/await}
 
-{#await bla}<p>loooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooong</p>{:then blubb}<p>loooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooong</p>{:catch}<p>loooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooong</p>{/await}
+{#await bla}
+  <p>loooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooong</p>
+{:then blubb}
+  <p>loooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooong</p>
+{:catch}
+  <p>loooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooong</p>
+{/await}
 
-{#await bla then blubb} <p>loooooooooooooooooooooong</p> {:catch} <p>loooooooooooooooooooooong</p> {/await}
+{#await bla then blubb}<p>loooooooooooooooooooooong</p>{:catch}<p>loooooooooooooooooooooong</p>{/await}

`````

### Actual (oxfmt)

`````svelte
{#await bla}
  <p>loooooooooooooooooooooong</p>
{:then blubb}
  <p>loooooooooooooooooooooong</p>
{:catch}
  <p>loooooooooooooooooooooong</p>
{/await}

{#await bla}
  <p>loooooooooooooooooooooong</p>
{:then blubb}
  <p>loooooooooooooooooooooong</p>
{:catch}
  <p>loooooooooooooooooooooong</p>
{/await}

{#await bla}
  <p>loooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooong</p>
{:then blubb}
  <p>loooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooong</p>
{:catch}
  <p>loooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooong</p>
{/await}

{#await bla then blubb}<p>loooooooooooooooooooooong</p>{:catch}<p>loooooooooooooooooooooong</p>{/await}

`````

### Expected (prettier)

`````svelte
{#await bla}<p>loooooooooooooooooooooong</p>{:then blubb}<p>loooooooooooooooooooooong</p>{:catch}<p>
    loooooooooooooooooooooong
  </p>{/await}

{#await bla}
  <p>loooooooooooooooooooooong</p>
{:then blubb}
  <p>loooooooooooooooooooooong</p>
{:catch}
  <p>loooooooooooooooooooooong</p>
{/await}

{#await bla}<p>loooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooong</p>{:then blubb}<p>loooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooong</p>{:catch}<p>loooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooong</p>{/await}

{#await bla then blubb} <p>loooooooooooooooooooooong</p> {:catch} <p>loooooooooooooooooooooong</p> {/await}

`````
