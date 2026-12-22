# externals/plugin-svelte-printer/empty-elements-no-newline.svelte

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
-<span> </span>
+<span></span>
 
 <div></div>
 
 <span
@@ -7,10 +7,9 @@
 ></span>
 
 <span
   class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"
->
-</span>
+></span>
 
 <div
   class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"
 ></div>

`````

### Actual (oxfmt)

`````svelte
<span></span>

<div></div>

<span
  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"
></span>

<span
  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"
></span>

<div
  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"
></div>

`````

### Expected (prettier)

`````svelte
<span> </span>

<div></div>

<span
  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"
></span>

<span
  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"
>
</span>

<div
  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"
></div>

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
@@ -2,14 +2,11 @@
 
 <div></div>
 
 <span
-  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class">
-</span>
+  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"></span>
 
 <span
-  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class">
-</span>
+  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"></span>
 
 <div
-  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class">
-</div>
+  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"></div>

`````

### Actual (oxfmt)

`````svelte
<span></span>

<div></div>

<span
  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"></span>

<span
  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"></span>

<div
  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class"></div>

`````

### Expected (prettier)

`````svelte
<span></span>

<div></div>

<span
  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class">
</span>

<span
  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class">
</span>

<div
  class="some classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome classsome class">
</div>

`````
