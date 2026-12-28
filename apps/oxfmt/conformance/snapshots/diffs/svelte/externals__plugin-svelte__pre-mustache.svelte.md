# externals/plugin-svelte/pre-mustache.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,12 +1,11 @@
 <pre>Hello,
-  world!   {JSON.stringify({ foo: "bar" }, null, 2)}Goodbye.
-  this text goes waaaaaaaaaaaaaaaaaaaaaaaaaaaaaayyyyyyyyyyyyyyyyyyyyyyyyyyy above the print width {{
-    a: true,
-  }} and the mustache should split it
-  <code>const asd = {variable};</code>
-      <code
-    >nested
+  world!   {JSON.stringify({   foo:'bar'},null,
+  2)}Goodbye.
+  this text goes waaaaaaaaaaaaaaaaaaaaaaaaaaaaaayyyyyyyyyyyyyyyyyyyyyyyyyyy above the print width {{a: true}} and the mustache should split it
+  <code>const asd = {
+    variable };</code>
+      <code>nested
 
         should
 
         stay

`````

### Actual (oxfmt)

`````svelte
<pre>Hello,
  world!   {JSON.stringify({   foo:'bar'},null,
  2)}Goodbye.
  this text goes waaaaaaaaaaaaaaaaaaaaaaaaaaaaaayyyyyyyyyyyyyyyyyyyyyyyyyyy above the print width {{a: true}} and the mustache should split it
  <code>const asd = {
    variable };</code>
      <code>nested

        should

        stay

        as is
      </code>
			this line is intended using tabs which should be preserved
</pre>

`````

### Expected (prettier)

`````svelte
<pre>Hello,
  world!   {JSON.stringify({ foo: "bar" }, null, 2)}Goodbye.
  this text goes waaaaaaaaaaaaaaaaaaaaaaaaaaaaaayyyyyyyyyyyyyyyyyyyyyyyyyyy above the print width {{
    a: true,
  }} and the mustache should split it
  <code>const asd = {variable};</code>
      <code
    >nested

        should

        stay

        as is
      </code>
			this line is intended using tabs which should be preserved
</pre>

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
@@ -1,10 +1,10 @@
 <pre>Hello,
-  world!   {JSON.stringify({ foo: 'bar' }, null, 2)}Goodbye.
-  this text goes waaaaaaaaaaaaaaaaaaaaaaaaaaaaaayyyyyyyyyyyyyyyyyyyyyyyyyyy above the print width {{
-    a: true,
-  }} and the mustache should split it
-  <code>const asd = {variable};</code>
+  world!   {JSON.stringify({   foo:'bar'},null,
+  2)}Goodbye.
+  this text goes waaaaaaaaaaaaaaaaaaaaaaaaaaaaaayyyyyyyyyyyyyyyyyyyyyyyyyyy above the print width {{a: true}} and the mustache should split it
+  <code>const asd = {
+    variable };</code>
       <code>nested
 
         should
 

`````

### Actual (oxfmt)

`````svelte
<pre>Hello,
  world!   {JSON.stringify({   foo:'bar'},null,
  2)}Goodbye.
  this text goes waaaaaaaaaaaaaaaaaaaaaaaaaaaaaayyyyyyyyyyyyyyyyyyyyyyyyyyy above the print width {{a: true}} and the mustache should split it
  <code>const asd = {
    variable };</code>
      <code>nested

        should

        stay

        as is
      </code>
			this line is intended using tabs which should be preserved
</pre>

`````

### Expected (prettier)

`````svelte
<pre>Hello,
  world!   {JSON.stringify({ foo: 'bar' }, null, 2)}Goodbye.
  this text goes waaaaaaaaaaaaaaaaaaaaaaaaaaaaaayyyyyyyyyyyyyyyyyyyyyyyyyyy above the print width {{
    a: true,
  }} and the mustache should split it
  <code>const asd = {variable};</code>
      <code>nested

        should

        stay

        as is
      </code>
			this line is intended using tabs which should be preserved
</pre>

`````
