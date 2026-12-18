# externals/plugin-svelte-printer/each-block-destructured-default-value.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,3 +1,10 @@
-{#each animals as { key, value = 1, arrayExpr = [{ a: true }], objectExpr = { a: true, b: [1] } }}
+{#each
+  animals as {
+    key,
+    value = 1,
+    arrayExpr = [{ a: true }],
+    objectExpr = { a: true, b: [1] },
+  }
+}
   <p>{key}: {value}</p>
 {/each}

`````

### Actual (oxfmt)

`````svelte
{#each
  animals as {
    key,
    value = 1,
    arrayExpr = [{ a: true }],
    objectExpr = { a: true, b: [1] },
  }
}
  <p>{key}: {value}</p>
{/each}

`````

### Expected (prettier)

`````svelte
{#each animals as { key, value = 1, arrayExpr = [{ a: true }], objectExpr = { a: true, b: [1] } }}
  <p>{key}: {value}</p>
{/each}

`````
