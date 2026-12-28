# externals/appwrite-console/listItem.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -2,8 +2,10 @@
   export let icon: string = null;
 </script>
 
 <li class="list-item">
-  <span class={icon ? `icon-${icon}` : "icon-check-circle"} aria-hidden="true"
+  <span
+    class={icon ? `icon-${icon}` : "icon-check-circle"}
+    aria-hidden="true"
   ></span>
   <slot />
 </li>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  export let icon: string = null;
</script>

<li class="list-item">
  <span
    class={icon ? `icon-${icon}` : "icon-check-circle"}
    aria-hidden="true"
  ></span>
  <slot />
</li>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  export let icon: string = null;
</script>

<li class="list-item">
  <span class={icon ? `icon-${icon}` : "icon-check-circle"} aria-hidden="true"
  ></span>
  <slot />
</li>

`````
