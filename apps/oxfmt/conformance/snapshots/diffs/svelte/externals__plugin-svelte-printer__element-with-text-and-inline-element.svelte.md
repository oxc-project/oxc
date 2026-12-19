# externals/plugin-svelte-printer/element-with-text-and-inline-element.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -3,7 +3,8 @@
     This is line A.
     <b>This is B. len(A + B) &gt; 80+ chars. len(b) lt; 80.</b>
   </p>
   <p>
-    This is line A. <b>This is B. len(A + B) &lt; 80 chars.</b>
+    This is line A.
+    <b>This is B. len(A + B) &lt; 80 chars.</b>
   </p>
 </div>

`````

### Actual (oxfmt)

`````svelte
<div>
  <p>
    This is line A.
    <b>This is B. len(A + B) &gt; 80+ chars. len(b) lt; 80.</b>
  </p>
  <p>
    This is line A.
    <b>This is B. len(A + B) &lt; 80 chars.</b>
  </p>
</div>

`````

### Expected (prettier)

`````svelte
<div>
  <p>
    This is line A.
    <b>This is B. len(A + B) &gt; 80+ chars. len(b) lt; 80.</b>
  </p>
  <p>
    This is line A. <b>This is B. len(A + B) &lt; 80 chars.</b>
  </p>
</div>

`````
