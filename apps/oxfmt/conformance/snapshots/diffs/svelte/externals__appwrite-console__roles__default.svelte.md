# externals/appwrite-console/roles/default.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -4,11 +4,11 @@
 
 <Base>
   <div class="u-flex-vertical u-gap-8">
     <p>
-      By default, all members are assigned a <span class="u-bold">
-        Developer
-      </span> role. You can change this at any time from your organization settings.
+      By default, all members are assigned a
+      <span class="u-bold">Developer</span> role. You can change this at any
+      time from your organization settings.
     </p>
     <p>
       <a
         class="link"
@@ -16,8 +16,9 @@
         rel="noopener noreferrer"
         href="https://appwrite.io/docs/advanced/platform/roles"
       >
         Learn more
-      </a> about roles.
+      </a>
+      about roles.
     </p>
   </div>
 </Base>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import Base from "./base.svelte";
</script>

<Base>
  <div class="u-flex-vertical u-gap-8">
    <p>
      By default, all members are assigned a
      <span class="u-bold">Developer</span> role. You can change this at any
      time from your organization settings.
    </p>
    <p>
      <a
        class="link"
        target="_blank"
        rel="noopener noreferrer"
        href="https://appwrite.io/docs/advanced/platform/roles"
      >
        Learn more
      </a>
      about roles.
    </p>
  </div>
</Base>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import Base from "./base.svelte";
</script>

<Base>
  <div class="u-flex-vertical u-gap-8">
    <p>
      By default, all members are assigned a <span class="u-bold">
        Developer
      </span> role. You can change this at any time from your organization settings.
    </p>
    <p>
      <a
        class="link"
        target="_blank"
        rel="noopener noreferrer"
        href="https://appwrite.io/docs/advanced/platform/roles"
      >
        Learn more
      </a> about roles.
    </p>
  </div>
</Base>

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
@@ -4,9 +4,10 @@
 
 <Base>
   <div class="u-flex-vertical u-gap-8">
     <p>
-      By default, all members are assigned a <span class="u-bold">Developer</span>
+      By default, all members are assigned a
+      <span class="u-bold">Developer</span>
       role. You can change this at any time from your organization settings.
     </p>
     <p>
       <a class="link" target="_blank" rel="noopener noreferrer" href="https://appwrite.io/docs/advanced/platform/roles">

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import Base from './base.svelte';
</script>

<Base>
  <div class="u-flex-vertical u-gap-8">
    <p>
      By default, all members are assigned a
      <span class="u-bold">Developer</span>
      role. You can change this at any time from your organization settings.
    </p>
    <p>
      <a class="link" target="_blank" rel="noopener noreferrer" href="https://appwrite.io/docs/advanced/platform/roles">
        Learn more
      </a>
      about roles.
    </p>
  </div>
</Base>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import Base from './base.svelte';
</script>

<Base>
  <div class="u-flex-vertical u-gap-8">
    <p>
      By default, all members are assigned a <span class="u-bold">Developer</span>
      role. You can change this at any time from your organization settings.
    </p>
    <p>
      <a class="link" target="_blank" rel="noopener noreferrer" href="https://appwrite.io/docs/advanced/platform/roles">
        Learn more
      </a>
      about roles.
    </p>
  </div>
</Base>

`````
