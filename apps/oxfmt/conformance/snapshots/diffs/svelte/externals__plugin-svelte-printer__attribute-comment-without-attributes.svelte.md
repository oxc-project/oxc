# externals/plugin-svelte-printer/attribute-comment-without-attributes.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -4,12 +4,11 @@
 <br /* comment */ />
 <div /* one */ /* two */>text</div>
 <div class="foo" /* a > b */></div>
 <div
-  class="foo"> // a > b
-</div>
+  class="foo" // a > b
+></div>
 <div
   // line comment
->
-</div>
+></div>
 <Component /* comment */ />
 <svelte:element this={tag} /* a > b */></svelte:element>

`````

### Actual (oxfmt)

`````svelte
<p /* a > b , c */></p>
<br /* a > b , c */ />
<p /* comment */></p>
<br /* comment */ />
<div /* one */ /* two */>text</div>
<div class="foo" /* a > b */></div>
<div
  class="foo" // a > b
></div>
<div
  // line comment
></div>
<Component /* comment */ />
<svelte:element this={tag} /* a > b */></svelte:element>

`````

### Expected (prettier)

`````svelte
<p /* a > b , c */></p>
<br /* a > b , c */ />
<p /* comment */></p>
<br /* comment */ />
<div /* one */ /* two */>text</div>
<div class="foo" /* a > b */></div>
<div
  class="foo"> // a > b
</div>
<div
  // line comment
>
</div>
<Component /* comment */ />
<svelte:element this={tag} /* a > b */></svelte:element>

`````
