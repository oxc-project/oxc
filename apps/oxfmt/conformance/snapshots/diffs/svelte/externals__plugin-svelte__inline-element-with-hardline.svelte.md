# externals/plugin-svelte/inline-element-with-hardline.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,7 +1,7 @@
-<a> asd</a>
+<a>asd</a>
 
-<a> asd<span>asd</span></a>
+<a>asd<span>asd</span></a>
 
-<a>asd </a>
+<a>asd</a>
 
-<a>asd<span>asd</span> </a>
+<a>asd<span>asd</span></a>

`````

### Actual (oxfmt)

`````svelte
<a>asd</a>

<a>asd<span>asd</span></a>

<a>asd</a>

<a>asd<span>asd</span></a>

`````

### Expected (prettier)

`````svelte
<a> asd</a>

<a> asd<span>asd</span></a>

<a>asd </a>

<a>asd<span>asd</span> </a>

`````
