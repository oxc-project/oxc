# externals/plugin-svelte/each-await-block-destructuring.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,16 +1,16 @@
-{#each arr as { a, b = '' }}
+{#each arr as { a, b = "" }}
   {a}
   {b}
 {/each}
 
-{#await promise then { a, b = '' }}
+{#await promise then { a, b = "" }}
   {a}
   {b}
 {/await}
 
 {#await promise}
   Loading
-{:then { a, b = '' }}
+{:then { a, b = "" }}
   {a}
   {b}
 {/await}

`````

### Actual (oxfmt)

`````svelte
{#each arr as { a, b = "" }}
  {a}
  {b}
{/each}

{#await promise then { a, b = "" }}
  {a}
  {b}
{/await}

{#await promise}
  Loading
{:then { a, b = "" }}
  {a}
  {b}
{/await}

`````

### Expected (prettier)

`````svelte
{#each arr as { a, b = '' }}
  {a}
  {b}
{/each}

{#await promise then { a, b = '' }}
  {a}
  {b}
{/await}

{#await promise}
  Loading
{:then { a, b = '' }}
  {a}
  {b}
{/await}

`````
