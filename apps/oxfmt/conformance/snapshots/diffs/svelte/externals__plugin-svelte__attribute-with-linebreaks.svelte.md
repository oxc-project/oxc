# externals/plugin-svelte/attribute-with-linebreaks.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,6 +1,6 @@
 <div
-  class=" {longExpressionThatForcesLinebreaks} longExpressionThatForcesLinebreaks longExpressionThatForcesLinebreaks"
+  class=" {longExpressionThatForcesLinebreaks} longExpressionThatForcesLinebreaks longExpressionThatForcesLinebreaks  "
   alt="When reformatting class attributes it is fine to trim and add new line breaks. 
 That's not the case with other attributes. "
   data-value={array.map((item) => {
     return item + 1;

`````

### Actual (oxfmt)

`````svelte
<div
  class=" {longExpressionThatForcesLinebreaks} longExpressionThatForcesLinebreaks longExpressionThatForcesLinebreaks  "
  alt="When reformatting class attributes it is fine to trim and add new line breaks. 
That's not the case with other attributes. "
  data-value={array.map((item) => {
    return item + 1;
  })}
></div>

`````

### Expected (prettier)

`````svelte
<div
  class=" {longExpressionThatForcesLinebreaks} longExpressionThatForcesLinebreaks longExpressionThatForcesLinebreaks"
  alt="When reformatting class attributes it is fine to trim and add new line breaks. 
That's not the case with other attributes. "
  data-value={array.map((item) => {
    return item + 1;
  })}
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
@@ -1,8 +1,7 @@
 <div
-  class=" {longExpressionThatForcesLinebreaks} longExpressionThatForcesLinebreaks longExpressionThatForcesLinebreaks"
+  class=" {longExpressionThatForcesLinebreaks} longExpressionThatForcesLinebreaks longExpressionThatForcesLinebreaks  "
   alt="When reformatting class attributes it is fine to trim and add new line breaks. 
 That's not the case with other attributes. "
   data-value={array.map((item) => {
     return item + 1;
-  })}>
-</div>
+  })}></div>

`````

### Actual (oxfmt)

`````svelte
<div
  class=" {longExpressionThatForcesLinebreaks} longExpressionThatForcesLinebreaks longExpressionThatForcesLinebreaks  "
  alt="When reformatting class attributes it is fine to trim and add new line breaks. 
That's not the case with other attributes. "
  data-value={array.map((item) => {
    return item + 1;
  })}></div>

`````

### Expected (prettier)

`````svelte
<div
  class=" {longExpressionThatForcesLinebreaks} longExpressionThatForcesLinebreaks longExpressionThatForcesLinebreaks"
  alt="When reformatting class attributes it is fine to trim and add new line breaks. 
That's not the case with other attributes. "
  data-value={array.map((item) => {
    return item + 1;
  })}>
</div>

`````
