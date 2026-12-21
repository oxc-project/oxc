# externals/plugin-svelte/inline-element-with-children-ws.svelte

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
 <b>
-  Foo <Tag />
+  Foo
+  <Tag />
 
   <Tag />
 </b>
 
@@ -10,5 +11,8 @@
 
   <Tag />
 </b>
 
-<span class="asd asd asd asd asd asd asd asda sd asd asd"><Component foo="bar" />Text</span>
+<span class="asd asd asd asd asd asd asd asda sd asd asd">
+  <Component foo="bar" />
+  Text
+</span>

`````

### Actual (oxfmt)

`````svelte
<b>
  Foo
  <Tag />

  <Tag />
</b>

<b>
  Foo
  <Tag />

  <Tag />
</b>

<span class="asd asd asd asd asd asd asd asda sd asd asd">
  <Component foo="bar" />
  Text
</span>

`````

### Expected (prettier)

`````svelte
<b>
  Foo <Tag />

  <Tag />
</b>

<b>
  Foo
  <Tag />

  <Tag />
</b>

<span class="asd asd asd asd asd asd asd asda sd asd asd"><Component foo="bar" />Text</span>

`````
