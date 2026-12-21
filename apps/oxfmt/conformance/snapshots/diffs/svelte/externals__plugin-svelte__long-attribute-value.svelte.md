# externals/plugin-svelte/long-attribute-value.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -35,8 +35,8 @@
     clean: [ensureString],
     validate: [minLength(6), maxLength(25)],
   }}
   class:fits={"short check that fits in one line" ? true : false}
-  class:breaks={"some really long condition check happening here"
-    ? true
-    : false}
+  class:breaks={
+    "some really long condition check happening here" ? true : false
+  }
 />

`````

### Actual (oxfmt)

`````svelte
<input
  type="password"
  use:fits={{ store: passwordStore, clean: [ensureString] }}
  use:breaks={{
    store: passwordStore,
    clean: [ensureString],
    validate: [minLength(6), maxLength(25)],
  }}
  on:fits={() => ""}
  on:breaks={() => {
    const a = "";
    a.toLowerCase();
  }}
  in:fits={{ store: passwordStore, clean: [ensureString] }}
  in:breaks={{
    store: passwordStore,
    clean: [ensureString],
    validate: [minLength(6), maxLength(25)],
  }}
  out:fits={{ store: passwordStore, clean: [ensureString] }}
  out:breaks={{
    store: passwordStore,
    clean: [ensureString],
    validate: [minLength(6), maxLength(25)],
  }}
  transition:fits={{ store: passwordStore, clean: [ensureString] }}
  transition:breaks={{
    store: passwordStore,
    clean: [ensureString],
    validate: [minLength(6), maxLength(25)],
  }}
  animate:fits={{ store: passwordStore, clean: [ensureString] }}
  animate:breaks={{
    store: passwordStore,
    clean: [ensureString],
    validate: [minLength(6), maxLength(25)],
  }}
  class:fits={"short check that fits in one line" ? true : false}
  class:breaks={
    "some really long condition check happening here" ? true : false
  }
/>

`````

### Expected (prettier)

`````svelte
<input
  type="password"
  use:fits={{ store: passwordStore, clean: [ensureString] }}
  use:breaks={{
    store: passwordStore,
    clean: [ensureString],
    validate: [minLength(6), maxLength(25)],
  }}
  on:fits={() => ""}
  on:breaks={() => {
    const a = "";
    a.toLowerCase();
  }}
  in:fits={{ store: passwordStore, clean: [ensureString] }}
  in:breaks={{
    store: passwordStore,
    clean: [ensureString],
    validate: [minLength(6), maxLength(25)],
  }}
  out:fits={{ store: passwordStore, clean: [ensureString] }}
  out:breaks={{
    store: passwordStore,
    clean: [ensureString],
    validate: [minLength(6), maxLength(25)],
  }}
  transition:fits={{ store: passwordStore, clean: [ensureString] }}
  transition:breaks={{
    store: passwordStore,
    clean: [ensureString],
    validate: [minLength(6), maxLength(25)],
  }}
  animate:fits={{ store: passwordStore, clean: [ensureString] }}
  animate:breaks={{
    store: passwordStore,
    clean: [ensureString],
    validate: [minLength(6), maxLength(25)],
  }}
  class:fits={"short check that fits in one line" ? true : false}
  class:breaks={"some really long condition check happening here"
    ? true
    : false}
/>

`````
