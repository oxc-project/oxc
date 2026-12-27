# externals/plugin-svelte/svelte-if-block-break.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,15 +1,19 @@
-{#if bla}<p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>
-    loooooooooooooooooooooooooooooong
-  </p>{/if}
+{#if bla}
+  <p>loooooooooooooooooooooooooooooong</p>
+{:else if blubb}
+  <p>loooooooooooooooooooooooooooooong</p>
+{/if}
 
 {#if bla}
   <p>loooooooooooooooooooooooooooooong</p>
 {:else if blubb}
   <p>loooooooooooooooooooooooooooooong</p>
 {/if}
 
-{#if bla}<p>loooooooooooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>
-    loooooooooooooooooooooooooooooong
-  </p>
-  <p>loooooooooooooooooooooooooooooong</p>{/if}
+{#if bla}
+  <p>loooooooooooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooooooooooong</p>
+{:else if blubb}
+  <p>loooooooooooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooooooooooong</p>
+{/if}

`````

### Actual (oxfmt)

`````svelte
{#if bla}
  <p>loooooooooooooooooooooooooooooong</p>
{:else if blubb}
  <p>loooooooooooooooooooooooooooooong</p>
{/if}

{#if bla}
  <p>loooooooooooooooooooooooooooooong</p>
{:else if blubb}
  <p>loooooooooooooooooooooooooooooong</p>
{/if}

{#if bla}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{:else if blubb}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{/if}

`````

### Expected (prettier)

`````svelte
{#if bla}<p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>
    loooooooooooooooooooooooooooooong
  </p>{/if}

{#if bla}
  <p>loooooooooooooooooooooooooooooong</p>
{:else if blubb}
  <p>loooooooooooooooooooooooooooooong</p>
{/if}

{#if bla}<p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>
    loooooooooooooooooooooooooooooong
  </p>
  <p>loooooooooooooooooooooooooooooong</p>{/if}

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
@@ -1,11 +1,11 @@
 {#if bla}<p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>loooooooooooooooooooooooooooooong</p>{/if}
 
+{#if bla}<p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>loooooooooooooooooooooooooooooong</p>{/if}
+
 {#if bla}
   <p>loooooooooooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooooooooooong</p>
 {:else if blubb}
   <p>loooooooooooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooooooooooong</p>
 {/if}
-
-{#if bla}<p>loooooooooooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>loooooooooooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooooooooooong</p>{/if}

`````

### Actual (oxfmt)

`````svelte
{#if bla}<p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>loooooooooooooooooooooooooooooong</p>{/if}

{#if bla}<p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>loooooooooooooooooooooooooooooong</p>{/if}

{#if bla}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{:else if blubb}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{/if}

`````

### Expected (prettier)

`````svelte
{#if bla}<p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>loooooooooooooooooooooooooooooong</p>{/if}

{#if bla}
  <p>loooooooooooooooooooooooooooooong</p>
{:else if blubb}
  <p>loooooooooooooooooooooooooooooong</p>
{/if}

{#if bla}<p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>{:else if blubb}<p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>{/if}

`````
