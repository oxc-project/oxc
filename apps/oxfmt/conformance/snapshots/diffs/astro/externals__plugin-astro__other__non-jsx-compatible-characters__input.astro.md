# externals/plugin-astro/other/non-jsx-compatible-characters/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -3,11 +3,9 @@
 {<div do.do={0}>Astro!</div>}
 
 {true && <div x-on:click.stop.prevent="console.log('yay');">blah</div>}
 
-{arr.map(() => (
-  <button {...object?.data} />
-))}
+{arr.map(() => <button {...object?.data} />)}
 
 {() => <button {object?.something}></button>}
 
 {<div something={object?.somethingelse}></div>}

`````

### Actual (oxfmt)

`````astro
{<div @do={0}>Astro!</div>}

{<div do.do={0}>Astro!</div>}

{true && <div x-on:click.stop.prevent="console.log('yay');">blah</div>}

{arr.map(() => <button {...object?.data} />)}

{() => <button {object?.something}></button>}

{<div something={object?.somethingelse}></div>}

`````

### Expected (prettier)

`````astro
{<div @do={0}>Astro!</div>}

{<div do.do={0}>Astro!</div>}

{true && <div x-on:click.stop.prevent="console.log('yay');">blah</div>}

{arr.map(() => (
  <button {...object?.data} />
))}

{() => <button {object?.something}></button>}

{<div something={object?.somethingelse}></div>}

`````
