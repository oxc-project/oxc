# externals/appwrite-console/estimatedCard.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,9 +1,17 @@
 <script lang="ts">
   import { Layout, Card } from "@appwrite.io/pink-svelte";
   export let gap:
-    "none" | "xxxs" | "xxs" | "xs" | "s" | "m" | "l" | "xl" | "xxl" | "xxxl" =
-    "l";
+    | "none"
+    | "xxxs"
+    | "xxs"
+    | "xs"
+    | "s"
+    | "m"
+    | "l"
+    | "xl"
+    | "xxl"
+    | "xxxl" = "l";
 </script>
 
 <Card.Base>
   <Layout.Stack {gap}>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Layout, Card } from "@appwrite.io/pink-svelte";
  export let gap:
    | "none"
    | "xxxs"
    | "xxs"
    | "xs"
    | "s"
    | "m"
    | "l"
    | "xl"
    | "xxl"
    | "xxxl" = "l";
</script>

<Card.Base>
  <Layout.Stack {gap}>
    <slot />
  </Layout.Stack>
</Card.Base>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Layout, Card } from "@appwrite.io/pink-svelte";
  export let gap:
    "none" | "xxxs" | "xxs" | "xs" | "s" | "m" | "l" | "xl" | "xxl" | "xxxl" =
    "l";
</script>

<Card.Base>
  <Layout.Stack {gap}>
    <slot />
  </Layout.Stack>
</Card.Base>

`````
