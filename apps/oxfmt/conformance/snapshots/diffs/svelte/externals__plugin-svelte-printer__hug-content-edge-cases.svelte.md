# externals/plugin-svelte-printer/hug-content-edge-cases.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,7 +1,5 @@
 <span class="some classsome classsome classsome classsome classsomeddddddd">
   hi
 </span>
 
-<span class="some classsome classsome classsome classsome classs">
-  hithere
-</span>
+<span class="some classsome classsome classsome classsome classs">hithere</span>

`````

### Actual (oxfmt)

`````svelte
<span class="some classsome classsome classsome classsome classsomeddddddd">
  hi
</span>

<span class="some classsome classsome classsome classsome classs">hithere</span>

`````

### Expected (prettier)

`````svelte
<span class="some classsome classsome classsome classsome classsomeddddddd">
  hi
</span>

<span class="some classsome classsome classsome classsome classs">
  hithere
</span>

`````
