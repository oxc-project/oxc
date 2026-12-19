# externals/plugin-svelte-printer/script-lang-typescript.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,5 +1,5 @@
 <script type="text/typescript">
-  const name: string = "world";
+    const name: string = "world";
 </script>
 
 <h1>Hello {name}!</h1>

`````

### Actual (oxfmt)

`````svelte
<script type="text/typescript">
    const name: string = "world";
</script>

<h1>Hello {name}!</h1>

`````

### Expected (prettier)

`````svelte
<script type="text/typescript">
  const name: string = "world";
</script>

<h1>Hello {name}!</h1>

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
@@ -1,5 +1,5 @@
 <script type="text/typescript">
-  const name: string = 'world';
+    const name: string = "world";
 </script>
 
 <h1>Hello {name}!</h1>

`````

### Actual (oxfmt)

`````svelte
<script type="text/typescript">
    const name: string = "world";
</script>

<h1>Hello {name}!</h1>

`````

### Expected (prettier)

`````svelte
<script type="text/typescript">
  const name: string = 'world';
</script>

<h1>Hello {name}!</h1>

`````
