# externals/appwrite-console/git/connectBehaviour.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -17,8 +17,8 @@
     Clone this template into a new Git repository or link it to an existing one.
   </LabelCard>
   <LabelCard value="later" bind:group={connectBehaviour}>
     <svelte:fragment slot="title">Connect later</svelte:fragment>
-    Deploy now and connect your version control later via CLI or Git integration in
-    your settings.
+    Deploy now and connect your version control later via CLI or Git integration
+    in your settings.
   </LabelCard>
 </Layout.Grid>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { LabelCard } from "$lib/components";
  import { Layout } from "@appwrite.io/pink-svelte";
  import { regionalConsoleVariables } from "$routes/(console)/project-[region]-[project]/store";

  const isVcsEnabled = $regionalConsoleVariables?._APP_VCS_ENABLED === true;
  export let connectBehaviour: "now" | "later" = isVcsEnabled ? "now" : "later";
</script>

<Layout.Grid columns={2} columnsXS={1}>
  <LabelCard
    value="now"
    bind:group={connectBehaviour}
    disabled={!isVcsEnabled}
    title="Connect your repository"
  >
    Clone this template into a new Git repository or link it to an existing one.
  </LabelCard>
  <LabelCard value="later" bind:group={connectBehaviour}>
    <svelte:fragment slot="title">Connect later</svelte:fragment>
    Deploy now and connect your version control later via CLI or Git integration
    in your settings.
  </LabelCard>
</Layout.Grid>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { LabelCard } from "$lib/components";
  import { Layout } from "@appwrite.io/pink-svelte";
  import { regionalConsoleVariables } from "$routes/(console)/project-[region]-[project]/store";

  const isVcsEnabled = $regionalConsoleVariables?._APP_VCS_ENABLED === true;
  export let connectBehaviour: "now" | "later" = isVcsEnabled ? "now" : "later";
</script>

<Layout.Grid columns={2} columnsXS={1}>
  <LabelCard
    value="now"
    bind:group={connectBehaviour}
    disabled={!isVcsEnabled}
    title="Connect your repository"
  >
    Clone this template into a new Git repository or link it to an existing one.
  </LabelCard>
  <LabelCard value="later" bind:group={connectBehaviour}>
    <svelte:fragment slot="title">Connect later</svelte:fragment>
    Deploy now and connect your version control later via CLI or Git integration in
    your settings.
  </LabelCard>
</Layout.Grid>

`````
