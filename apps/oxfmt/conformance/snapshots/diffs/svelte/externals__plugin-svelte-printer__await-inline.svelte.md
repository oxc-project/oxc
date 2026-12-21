# externals/plugin-svelte-printer/await-inline.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,3 +1,3 @@
 {#await promise}loading{:then value}{value}{:catch error}{error.message}{/await}
 
-{#await p} l {:then v} <p>{v}</p> {:catch e} {e.m} {/await}
+{#await p}l{:then v}<p>{v}</p>{:catch e}{e.m}{/await}

`````

### Actual (oxfmt)

`````svelte
{#await promise}loading{:then value}{value}{:catch error}{error.message}{/await}

{#await p}l{:then v}<p>{v}</p>{:catch e}{e.m}{/await}

`````

### Expected (prettier)

`````svelte
{#await promise}loading{:then value}{value}{:catch error}{error.message}{/await}

{#await p} l {:then v} <p>{v}</p> {:catch e} {e.m} {/await}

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
@@ -1,3 +1,3 @@
 {#await promise}loading{:then value}{value}{:catch error}{error.message}{/await}
 
-{#await p} l {:then v} <p>{v}</p> {:catch e} {e.m} {/await}
+{#await p}l{:then v}<p>{v}</p>{:catch e}{e.m}{/await}

`````

### Actual (oxfmt)

`````svelte
{#await promise}loading{:then value}{value}{:catch error}{error.message}{/await}

{#await p}l{:then v}<p>{v}</p>{:catch e}{e.m}{/await}

`````

### Expected (prettier)

`````svelte
{#await promise}loading{:then value}{value}{:catch error}{error.message}{/await}

{#await p} l {:then v} <p>{v}</p> {:catch e} {e.m} {/await}

`````
