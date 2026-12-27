# externals/plugin-svelte-printer/snippet-ts.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,6 +1,5 @@
-<script lang="ts">
-</script>
+<script lang="ts"></script>
 
 {#snippet test1(arg: string)}
   foo
 {/snippet}

`````

### Actual (oxfmt)

`````svelte
<script lang="ts"></script>

{#snippet test1(arg: string)}
  foo
{/snippet}

{#snippet test2(arg: (typeof obj)["key"])}
  foo
{/snippet}

{#snippet test3({ onselect }: { onselect: (value: string) => void })}
  foo
{/snippet}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
</script>

{#snippet test1(arg: string)}
  foo
{/snippet}

{#snippet test2(arg: (typeof obj)["key"])}
  foo
{/snippet}

{#snippet test3({ onselect }: { onselect: (value: string) => void })}
  foo
{/snippet}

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
@@ -1,6 +1,5 @@
-<script lang="ts">
-</script>
+<script lang="ts"></script>
 
 {#snippet test1(arg: string)}
   foo
 {/snippet}

`````

### Actual (oxfmt)

`````svelte
<script lang="ts"></script>

{#snippet test1(arg: string)}
  foo
{/snippet}

{#snippet test2(arg: (typeof obj)['key'])}
  foo
{/snippet}

{#snippet test3({ onselect }: { onselect: (value: string) => void })}
  foo
{/snippet}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
</script>

{#snippet test1(arg: string)}
  foo
{/snippet}

{#snippet test2(arg: (typeof obj)['key'])}
  foo
{/snippet}

{#snippet test3({ onselect }: { onselect: (value: string) => void })}
  foo
{/snippet}

`````
