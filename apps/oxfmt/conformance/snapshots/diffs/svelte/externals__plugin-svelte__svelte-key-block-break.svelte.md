# externals/plugin-svelte/svelte-key-block-break.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,6 +1,8 @@
-{#key bla}<p>loooooooooooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooooooooooong</p>{/key}
+{#key bla}
+  <p>loooooooooooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooooooooooong</p>
+{/key}
 
 {#key bla}
   <p>loooooooooooooooooooooooooooooong</p>
   <p>loooooooooooooooooooooooooooooong</p>
@@ -10,8 +12,10 @@
   <span>loooooooooooooooooooooooooooooong</span>
   <span>loooooooooooooooooooooooooooooong</span>
 {/key}
 
-{#key bla}<p>loooooooooooooooooooooooooooooong</p>
+{#key bla}
   <p>loooooooooooooooooooooooooooooong</p>
   <p>loooooooooooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooooooooooong</p>{/key}
+  <p>loooooooooooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooooooooooong</p>
+{/key}

`````

### Actual (oxfmt)

`````svelte
{#key bla}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{/key}

{#key bla}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{/key}

{#key bla}
  <span>loooooooooooooooooooooooooooooong</span>
  <span>loooooooooooooooooooooooooooooong</span>
{/key}

{#key bla}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{/key}

`````

### Expected (prettier)

`````svelte
{#key bla}<p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>{/key}

{#key bla}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{/key}

{#key bla}
  <span>loooooooooooooooooooooooooooooong</span>
  <span>loooooooooooooooooooooooooooooong</span>
{/key}

{#key bla}<p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>{/key}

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
@@ -1,6 +1,8 @@
-{#key bla}<p>loooooooooooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooooooooooong</p>{/key}
+{#key bla}
+  <p>loooooooooooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooooooooooong</p>
+{/key}
 
 {#key bla}
   <p>loooooooooooooooooooooooooooooong</p>
   <p>loooooooooooooooooooooooooooooong</p>
@@ -10,8 +12,10 @@
   <span>loooooooooooooooooooooooooooooong</span>
   <span>loooooooooooooooooooooooooooooong</span>
 {/key}
 
-{#key bla}<p>loooooooooooooooooooooooooooooong</p>
+{#key bla}
   <p>loooooooooooooooooooooooooooooong</p>
   <p>loooooooooooooooooooooooooooooong</p>
-  <p>loooooooooooooooooooooooooooooong</p>{/key}
+  <p>loooooooooooooooooooooooooooooong</p>
+  <p>loooooooooooooooooooooooooooooong</p>
+{/key}

`````

### Actual (oxfmt)

`````svelte
{#key bla}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{/key}

{#key bla}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{/key}

{#key bla}
  <span>loooooooooooooooooooooooooooooong</span>
  <span>loooooooooooooooooooooooooooooong</span>
{/key}

{#key bla}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{/key}

`````

### Expected (prettier)

`````svelte
{#key bla}<p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>{/key}

{#key bla}
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
{/key}

{#key bla}
  <span>loooooooooooooooooooooooooooooong</span>
  <span>loooooooooooooooooooooooooooooong</span>
{/key}

{#key bla}<p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>
  <p>loooooooooooooooooooooooooooooong</p>{/key}

`````
