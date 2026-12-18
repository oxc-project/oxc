# externals/plugin-svelte/pre-and-textarea-keep-hugging.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,8 +1,9 @@
-<pre class="whitespace-pre-wrap font-mono text-sm leading-relaxed"><span
-    class="text-muted-foreground">const</span
-  > value = <span>1</span>;</pre>
+<pre
+  class="whitespace-pre-wrap font-mono text-sm leading-relaxed"
+><span class="text-muted-foreground">const</span> value = <span>1</span>;</pre>
 
 <textarea
   class="w-full rounded-md border px-3 py-2 text-sm"
-  placeholder="Write something long here">Initial text</textarea
+  placeholder="Write something long here"
 >
+Initial text</textarea>

`````

### Actual (oxfmt)

`````svelte
<pre
  class="whitespace-pre-wrap font-mono text-sm leading-relaxed"
><span class="text-muted-foreground">const</span> value = <span>1</span>;</pre>

<textarea
  class="w-full rounded-md border px-3 py-2 text-sm"
  placeholder="Write something long here"
>
Initial text</textarea>

`````

### Expected (prettier)

`````svelte
<pre class="whitespace-pre-wrap font-mono text-sm leading-relaxed"><span
    class="text-muted-foreground">const</span
  > value = <span>1</span>;</pre>

<textarea
  class="w-full rounded-md border px-3 py-2 text-sm"
  placeholder="Write something long here">Initial text</textarea
>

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
@@ -1,6 +1,5 @@
-<pre class="whitespace-pre-wrap font-mono text-sm leading-relaxed"><span
-    class="text-muted-foreground">const</span> value = <span>1</span>;</pre>
+<pre
+  class="whitespace-pre-wrap font-mono text-sm leading-relaxed"><span class="text-muted-foreground">const</span> value = <span>1</span>;</pre>
 
-<textarea
-  class="w-full rounded-md border px-3 py-2 text-sm"
-  placeholder="Write something long here">Initial text</textarea>
+<textarea class="w-full rounded-md border px-3 py-2 text-sm" placeholder="Write something long here">
+Initial text</textarea>

`````

### Actual (oxfmt)

`````svelte
<pre
  class="whitespace-pre-wrap font-mono text-sm leading-relaxed"><span class="text-muted-foreground">const</span> value = <span>1</span>;</pre>

<textarea class="w-full rounded-md border px-3 py-2 text-sm" placeholder="Write something long here">
Initial text</textarea>

`````

### Expected (prettier)

`````svelte
<pre class="whitespace-pre-wrap font-mono text-sm leading-relaxed"><span
    class="text-muted-foreground">const</span> value = <span>1</span>;</pre>

<textarea
  class="w-full rounded-md border px-3 py-2 text-sm"
  placeholder="Write something long here">Initial text</textarea>

`````
