# externals/plugin-svelte/svelte-each-block-break.svelte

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
-{#each bla as blubb}<p>loooooooooooooooooooooooooooooong</p>{:else}<p>
-    loooooooooooooooooooooooooooooong
-  </p>{/each}
+{#each bla as blubb}
+  <p>loooooooooooooooooooooooooooooong</p>
+{:else}
+  <p>loooooooooooooooooooooooooooooong</p>
+{/each}
 
 {#each bla as blubb}
   <p>loooooooooooooooooooooooooooooong</p>
 {:else}
   <p>loooooooooooooooooooooooooooooong</p>
 {/each}
 
-{#each bla as blubb}<p>loooooooooooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooooooooooong</p>{:else}<p>
-    loooooooooooooooooooooooooooooong
-  </p>
-  <p>loooooooooooooooooooooooooooooong</p>{/each}
+{#each bla as blubb}
+  <p>loooooooooooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooooooooooong</p>
+{:else}
+  <p>loooooooooooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooooooooooong</p>
+{/each}

`````

### Actual (oxfmt)

`````svelte
{#each bla as blubb}
  <p>loooooooooooooooooooooooooooooong</p>
{:else}
  <p>loooooooooooooooooooooooooooooong</p>
{/each}

{#each bla as blubb}
  <p>loooooooooooooooooooooooooooooong</p>
{:else}
  <p>loooooooooooooooooooooooooooooong</p>
{/each}

{#each bla as blubb}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{:else}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{/each}

`````

### Expected (prettier)

`````svelte
{#each bla as blubb}<p>loooooooooooooooooooooooooooooong</p>{:else}<p>
    loooooooooooooooooooooooooooooong
  </p>{/each}

{#each bla as blubb}
  <p>loooooooooooooooooooooooooooooong</p>
{:else}
  <p>loooooooooooooooooooooooooooooong</p>
{/each}

{#each bla as blubb}<p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>{:else}<p>
    loooooooooooooooooooooooooooooong
  </p>
  <p>loooooooooooooooooooooooooooooong</p>{/each}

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
 {#each bla as blubb}<p>loooooooooooooooooooooooooooooong</p>{:else}<p>loooooooooooooooooooooooooooooong</p>{/each}
 
+{#each bla as blubb}<p>loooooooooooooooooooooooooooooong</p>{:else}<p>loooooooooooooooooooooooooooooong</p>{/each}
+
 {#each bla as blubb}
   <p>loooooooooooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooooooooooong</p>
 {:else}
   <p>loooooooooooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooooooooooong</p>
 {/each}
-
-{#each bla as blubb}<p>loooooooooooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooooooooooong</p>{:else}<p>loooooooooooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooooooooooong</p>{/each}

`````

### Actual (oxfmt)

`````svelte
{#each bla as blubb}<p>loooooooooooooooooooooooooooooong</p>{:else}<p>loooooooooooooooooooooooooooooong</p>{/each}

{#each bla as blubb}<p>loooooooooooooooooooooooooooooong</p>{:else}<p>loooooooooooooooooooooooooooooong</p>{/each}

{#each bla as blubb}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{:else}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{/each}

`````

### Expected (prettier)

`````svelte
{#each bla as blubb}<p>loooooooooooooooooooooooooooooong</p>{:else}<p>loooooooooooooooooooooooooooooong</p>{/each}

{#each bla as blubb}
  <p>loooooooooooooooooooooooooooooong</p>
{:else}
  <p>loooooooooooooooooooooooooooooong</p>
{/each}

{#each bla as blubb}<p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>{:else}<p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>{/each}

`````
