# externals/plugin-svelte/block-element-with-children-no-ws.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,5 +1,6 @@
 <div>
-  Foo <Tag />
+  Foo
+  <Tag />
 
   <Tag />
 </div>

`````

### Actual (oxfmt)

`````svelte
<div>
  Foo
  <Tag />

  <Tag />
</div>

`````

### Expected (prettier)

`````svelte
<div>
  Foo <Tag />

  <Tag />
</div>

`````
