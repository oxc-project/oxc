# externals/plugin-svelte/attributes-class.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -8,18 +8,14 @@
 >
   Copy
 </div>
 <span
-  class="bg-green-500 text-gray-100 hover:bg-green-400 flex
-    
-    items-center px-4 py-2 border border-l-0 rounded-r"
+  class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r"
 >
   Copy
 </span>
 <p
-  class="bg-green-500
-    text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r
-    "
+  class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r"
 >
   Copy
 </p>
 

`````

### Actual (oxfmt)

`````svelte
<button
  class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r"
>
  Copy
</button>
<div
  class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r"
>
  Copy
</div>
<span
  class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r"
>
  Copy
</span>
<p
  class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r"
>
  Copy
</p>

<P class="leave me   alone   because I'm a prop  " />

`````

### Expected (prettier)

`````svelte
<button
  class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r"
>
  Copy
</button>
<div
  class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r"
>
  Copy
</div>
<span
  class="bg-green-500 text-gray-100 hover:bg-green-400 flex
    
    items-center px-4 py-2 border border-l-0 rounded-r"
>
  Copy
</span>
<p
  class="bg-green-500
    text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r
    "
>
  Copy
</p>

<P class="leave me   alone   because I'm a prop  " />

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
@@ -3,18 +3,12 @@
 </button>
 <div class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r">
   Copy
 </div>
-<span
-  class="bg-green-500 text-gray-100 hover:bg-green-400 flex
-    
-    items-center px-4 py-2 border border-l-0 rounded-r">
+<span class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r">
   Copy
 </span>
-<p
-  class="bg-green-500
-    text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r
-    ">
+<p class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r">
   Copy
 </p>
 
 <P class="leave me   alone   because I'm a prop  " />

`````

### Actual (oxfmt)

`````svelte
<button class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r">
  Copy
</button>
<div class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r">
  Copy
</div>
<span class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r">
  Copy
</span>
<p class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r">
  Copy
</p>

<P class="leave me   alone   because I'm a prop  " />

`````

### Expected (prettier)

`````svelte
<button class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r">
  Copy
</button>
<div class="bg-green-500 text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r">
  Copy
</div>
<span
  class="bg-green-500 text-gray-100 hover:bg-green-400 flex
    
    items-center px-4 py-2 border border-l-0 rounded-r">
  Copy
</span>
<p
  class="bg-green-500
    text-gray-100 hover:bg-green-400 flex items-center px-4 py-2 border border-l-0 rounded-r
    ">
  Copy
</p>

<P class="leave me   alone   because I'm a prop  " />

`````
