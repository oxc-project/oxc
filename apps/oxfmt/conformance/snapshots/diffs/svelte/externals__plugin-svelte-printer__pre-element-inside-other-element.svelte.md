# externals/plugin-svelte-printer/pre-element-inside-other-element.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,6 +1,7 @@
 <div>
-  <pre>foo
+  <pre>
+foo
 bar
 
     <b>bold</b>     <div>d</div>
 

`````

### Actual (oxfmt)

`````svelte
<div>
  <pre>
foo
bar

    <b>bold</b>     <div>d</div>



    <b>bold</b>     <div>d</div>

baz</pre>
</div>

`````

### Expected (prettier)

`````svelte
<div>
  <pre>foo
bar

    <b>bold</b>     <div>d</div>



    <b>bold</b>     <div>d</div>

baz</pre>
</div>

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
@@ -1,6 +1,7 @@
 <div>
-  <pre>foo
+  <pre>
+foo
 bar
 
     <b>bold</b>     <div>d</div>
 

`````

### Actual (oxfmt)

`````svelte
<div>
  <pre>
foo
bar

    <b>bold</b>     <div>d</div>



    <b>bold</b>     <div>d</div>

baz</pre>
</div>

`````

### Expected (prettier)

`````svelte
<div>
  <pre>foo
bar

    <b>bold</b>     <div>d</div>



    <b>bold</b>     <div>d</div>

baz</pre>
</div>

`````
