# externals/plugin-svelte/component-treated-as-inline-element.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,5 +1,14 @@
-<p><ExternalLink href="https://www.buymeacoffee.com">buy</ExternalLink>!</p>
+<p>
+  <ExternalLink href="https://www.buymeacoffee.com">buy</ExternalLink>
+  !
+</p>
 
-<p><ExternalLink href="https://www.buymeacoffee.com">buy me a</ExternalLink>!</p>
+<p>
+  <ExternalLink href="https://www.buymeacoffee.com">buy me a</ExternalLink>
+  !
+</p>
 
-<p><ExternalLink href="https://www.buymeacoffee.com">buy me a coffee</ExternalLink>!</p>
+<p>
+  <ExternalLink href="https://www.buymeacoffee.com">buy me a coffee</ExternalLink>
+  !
+</p>

`````

### Actual (oxfmt)

`````svelte
<p>
  <ExternalLink href="https://www.buymeacoffee.com">buy</ExternalLink>
  !
</p>

<p>
  <ExternalLink href="https://www.buymeacoffee.com">buy me a</ExternalLink>
  !
</p>

<p>
  <ExternalLink href="https://www.buymeacoffee.com">buy me a coffee</ExternalLink>
  !
</p>

`````

### Expected (prettier)

`````svelte
<p><ExternalLink href="https://www.buymeacoffee.com">buy</ExternalLink>!</p>

<p><ExternalLink href="https://www.buymeacoffee.com">buy me a</ExternalLink>!</p>

<p><ExternalLink href="https://www.buymeacoffee.com">buy me a coffee</ExternalLink>!</p>

`````
