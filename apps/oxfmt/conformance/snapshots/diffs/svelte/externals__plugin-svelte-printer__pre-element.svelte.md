# externals/plugin-svelte-printer/pre-element.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,2 +1,3 @@
-<pre>foo
+<pre>
+foo
 bar baz</pre>

`````

### Actual (oxfmt)

`````svelte
<pre>
foo
bar baz</pre>

`````

### Expected (prettier)

`````svelte
<pre>foo
bar baz</pre>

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
@@ -1,2 +1,3 @@
-<pre>foo
+<pre>
+foo
 bar baz</pre>

`````

### Actual (oxfmt)

`````svelte
<pre>
foo
bar baz</pre>

`````

### Expected (prettier)

`````svelte
<pre>foo
bar baz</pre>

`````
