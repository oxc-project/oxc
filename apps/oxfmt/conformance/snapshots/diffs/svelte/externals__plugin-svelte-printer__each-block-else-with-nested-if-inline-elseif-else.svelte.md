# externals/plugin-svelte-printer/each-block-else-with-nested-if-inline-elseif-else.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -2,6 +2,10 @@
   <p>{animal}</p>
 {:else}
   {#if type === "dog"}
     no dogs
-  {:else if type === "cat"}no cats{:else}no animals{/if}
+  {:else if type === "cat"}
+    no cats
+  {:else}
+    no animals
+  {/if}
 {/each}

`````

### Actual (oxfmt)

`````svelte
{#each animals as animal}
  <p>{animal}</p>
{:else}
  {#if type === "dog"}
    no dogs
  {:else if type === "cat"}
    no cats
  {:else}
    no animals
  {/if}
{/each}

`````

### Expected (prettier)

`````svelte
{#each animals as animal}
  <p>{animal}</p>
{:else}
  {#if type === "dog"}
    no dogs
  {:else if type === "cat"}no cats{:else}no animals{/if}
{/each}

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
@@ -2,6 +2,10 @@
   <p>{animal}</p>
 {:else}
   {#if type === 'dog'}
     no dogs
-  {:else if type === 'cat'}no cats{:else}no animals{/if}
+  {:else if type === 'cat'}
+    no cats
+  {:else}
+    no animals
+  {/if}
 {/each}

`````

### Actual (oxfmt)

`````svelte
{#each animals as animal}
  <p>{animal}</p>
{:else}
  {#if type === 'dog'}
    no dogs
  {:else if type === 'cat'}
    no cats
  {:else}
    no animals
  {/if}
{/each}

`````

### Expected (prettier)

`````svelte
{#each animals as animal}
  <p>{animal}</p>
{:else}
  {#if type === 'dog'}
    no dogs
  {:else if type === 'cat'}no cats{:else}no animals{/if}
{/each}

`````
