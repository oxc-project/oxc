# externals/plugin-svelte/inline-element-with-children-no-ws.svelte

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
 <b>
-  Foo <Tag />
+  Foo
+  <Tag />
 
   <Tag />
 </b>

`````

### Actual (oxfmt)

`````svelte
<b>
  Foo
  <Tag />

  <Tag />
</b>

`````

### Expected (prettier)

`````svelte
<b>
  Foo <Tag />

  <Tag />
</b>

`````
