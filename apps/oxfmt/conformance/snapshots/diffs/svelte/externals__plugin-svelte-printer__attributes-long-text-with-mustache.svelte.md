# externals/plugin-svelte-printer/attributes-long-text-with-mustache.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -5,6 +5,5 @@
     --shadow-h: {shadows[shadowHover]};
     --shadow-a: {shadows[shadowActive]};
     --opacity: {disabled ? 0.5 : 1.0}
     
-       I'm unaffected">
-</button>
+       I'm unaffected"></button>

`````

### Actual (oxfmt)

`````svelte
<button
  style="color: {color};font-size: {fontSize};--bg-color: {bgColor}; --bg-hover: {bgHover};
    --bg-active: {bgActive};--radius: {round};--ripple: {rippleColor};height: {height};width: {width};min-width: {width};
    --shadow: {shadows[shadow]};
    --shadow-h: {shadows[shadowHover]};
    --shadow-a: {shadows[shadowActive]};
    --opacity: {disabled ? 0.5 : 1.0}
    
       I'm unaffected"></button>

`````

### Expected (prettier)

`````svelte
<button
  style="color: {color};font-size: {fontSize};--bg-color: {bgColor}; --bg-hover: {bgHover};
    --bg-active: {bgActive};--radius: {round};--ripple: {rippleColor};height: {height};width: {width};min-width: {width};
    --shadow: {shadows[shadow]};
    --shadow-h: {shadows[shadowHover]};
    --shadow-a: {shadows[shadowActive]};
    --opacity: {disabled ? 0.5 : 1.0}
    
       I'm unaffected">
</button>

`````
