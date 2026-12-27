# externals/plugin-svelte/prettier-ignore-range-2.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,16 +1,12 @@
+<!-- prettier-ignore-end -->
 <script>
   const a = true;
 </script>
 
 <div>I need to adhere sadly</div>
 
 <!-- prettier-ignore-start -->
 
-<div      > format madness here </div>
+<div>format madness here</div>
 
-<p>
-    I'm
-    freeeee!
-</p>
-
-<!-- prettier-ignore-end -->
+<p>I'm freeeee!</p>

`````

### Actual (oxfmt)

`````svelte
<!-- prettier-ignore-end -->
<script>
  const a = true;
</script>

<div>I need to adhere sadly</div>

<!-- prettier-ignore-start -->

<div>format madness here</div>

<p>I'm freeeee!</p>

`````

### Expected (prettier)

`````svelte
<script>
  const a = true;
</script>

<div>I need to adhere sadly</div>

<!-- prettier-ignore-start -->

<div      > format madness here </div>

<p>
    I'm
    freeeee!
</p>

<!-- prettier-ignore-end -->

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
@@ -1,16 +1,12 @@
+<!-- prettier-ignore-end -->
 <script>
   const a = true;
 </script>
 
 <div>I need to adhere sadly</div>
 
 <!-- prettier-ignore-start -->
 
-<div      > format madness here </div>
+<div>format madness here</div>
 
-<p>
-    I'm
-    freeeee!
-</p>
-
-<!-- prettier-ignore-end -->
+<p>I'm freeeee!</p>

`````

### Actual (oxfmt)

`````svelte
<!-- prettier-ignore-end -->
<script>
  const a = true;
</script>

<div>I need to adhere sadly</div>

<!-- prettier-ignore-start -->

<div>format madness here</div>

<p>I'm freeeee!</p>

`````

### Expected (prettier)

`````svelte
<script>
  const a = true;
</script>

<div>I need to adhere sadly</div>

<!-- prettier-ignore-start -->

<div      > format madness here </div>

<p>
    I'm
    freeeee!
</p>

<!-- prettier-ignore-end -->

`````
