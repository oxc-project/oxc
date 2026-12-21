# externals/plugin-svelte-printer/prettier-ignore-range.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -5,14 +5,11 @@
 <div>I need to adhere sadly</div>
 
 <!-- prettier-ignore-start -->
 
-<div      > format madness here </div>
+<div>format madness here</div>
 
-<p>
-    I'm
-    freeeee!
-</p>
+<p>I'm freeeee!</p>
 
 <!-- prettier-ignore-end -->
 
 <div>I need to adhere sadly</div>

`````

### Actual (oxfmt)

`````svelte
<script>
  const a = true;
</script>

<div>I need to adhere sadly</div>

<!-- prettier-ignore-start -->

<div>format madness here</div>

<p>I'm freeeee!</p>

<!-- prettier-ignore-end -->

<div>I need to adhere sadly</div>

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

<div>I need to adhere sadly</div>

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
@@ -5,14 +5,11 @@
 <div>I need to adhere sadly</div>
 
 <!-- prettier-ignore-start -->
 
-<div      > format madness here </div>
+<div>format madness here</div>
 
-<p>
-    I'm
-    freeeee!
-</p>
+<p>I'm freeeee!</p>
 
 <!-- prettier-ignore-end -->
 
 <div>I need to adhere sadly</div>

`````

### Actual (oxfmt)

`````svelte
<script>
  const a = true;
</script>

<div>I need to adhere sadly</div>

<!-- prettier-ignore-start -->

<div>format madness here</div>

<p>I'm freeeee!</p>

<!-- prettier-ignore-end -->

<div>I need to adhere sadly</div>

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

<div>I need to adhere sadly</div>

`````
