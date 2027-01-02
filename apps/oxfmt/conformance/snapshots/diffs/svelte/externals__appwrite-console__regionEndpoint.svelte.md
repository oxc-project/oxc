# externals/appwrite-console/regionEndpoint.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -26,9 +26,9 @@
     copyText={`Copy endpoint (${region.name})`}
   >
     <Tag size="xs" variant="code">
       <Icon icon={IconDuplicate} size="s" slot="start" />
-      <span class="endpoint-label"> API endpoint </span>
+      <span class="endpoint-label">API endpoint</span>
       {#if flagSrc}
         <img class="region-flag" src={flagSrc} alt={region?.name} />
       {/if}
     </Tag>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Copy } from ".";
  import { sdk } from "$lib/stores/sdk";
  import { Icon, Tag } from "@appwrite.io/pink-svelte";
  import { IconDuplicate } from "@appwrite.io/pink-icons-svelte";
  import { Flag, type Models } from "@appwrite.io/console";
  import { isValueOfStringEnum } from "$lib/helpers/types";
  import { getProjectEndpoint } from "$lib/helpers/project";

  export let region: Models.ConsoleRegion;

  $: flagSrc =
    region && isValueOfStringEnum(Flag, region.flag)
      ? sdk.forConsole.avatars.getFlag({
          code: region.flag,
          width: 30,
          height: 20,
          quality: 100,
        })
      : "";
</script>

{#if region}
  <Copy
    value={getProjectEndpoint()}
    copyText={`Copy endpoint (${region.name})`}
  >
    <Tag size="xs" variant="code">
      <Icon icon={IconDuplicate} size="s" slot="start" />
      <span class="endpoint-label">API endpoint</span>
      {#if flagSrc}
        <img class="region-flag" src={flagSrc} alt={region?.name} />
      {/if}
    </Tag>
  </Copy>
{/if}

<style>
  .endpoint-label {
    white-space: nowrap;
    overflow: hidden;
    word-break: break-all;
  }

  .region-flag {
    width: 16px;
    height: 12px;
    border-radius: 2.5px;
    margin-inline-start: 6px;
  }
</style>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Copy } from ".";
  import { sdk } from "$lib/stores/sdk";
  import { Icon, Tag } from "@appwrite.io/pink-svelte";
  import { IconDuplicate } from "@appwrite.io/pink-icons-svelte";
  import { Flag, type Models } from "@appwrite.io/console";
  import { isValueOfStringEnum } from "$lib/helpers/types";
  import { getProjectEndpoint } from "$lib/helpers/project";

  export let region: Models.ConsoleRegion;

  $: flagSrc =
    region && isValueOfStringEnum(Flag, region.flag)
      ? sdk.forConsole.avatars.getFlag({
          code: region.flag,
          width: 30,
          height: 20,
          quality: 100,
        })
      : "";
</script>

{#if region}
  <Copy
    value={getProjectEndpoint()}
    copyText={`Copy endpoint (${region.name})`}
  >
    <Tag size="xs" variant="code">
      <Icon icon={IconDuplicate} size="s" slot="start" />
      <span class="endpoint-label"> API endpoint </span>
      {#if flagSrc}
        <img class="region-flag" src={flagSrc} alt={region?.name} />
      {/if}
    </Tag>
  </Copy>
{/if}

<style>
  .endpoint-label {
    white-space: nowrap;
    overflow: hidden;
    word-break: break-all;
  }

  .region-flag {
    width: 16px;
    height: 12px;
    border-radius: 2.5px;
    margin-inline-start: 6px;
  }
</style>

`````
