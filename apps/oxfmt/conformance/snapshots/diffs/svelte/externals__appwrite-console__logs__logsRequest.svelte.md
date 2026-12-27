# externals/appwrite-console/logs/logsRequest.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -73,9 +73,10 @@
         {root}
         active={requestTab === "headers"}
         on:click={() => (requestTab = "headers")}
       >
-        Headers <Badge
+        Headers
+        <Badge
           variant="secondary"
           size="s"
           content={selectedLog?.requestHeaders?.length?.toString()}
         />
@@ -140,11 +141,11 @@
       </Table.Root>
 
       <Input.Helper state="default">
         <span>
-          Missing headers? Check the <Link variant="muted" {href} external>
-            docs
-          </Link> to see the supported data and how to log it.
+          Missing headers? Check the
+          <Link variant="muted" {href} external>docs</Link> to see the supported
+          data and how to log it.
         </span>
       </Input.Helper>
     {:else}
       <Card padding="xs" radius="s">

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Card } from "$lib/components";
  import { Link } from "$lib/elements";
  import type { Models } from "@appwrite.io/console";
  import {
    Badge,
    Divider,
    Input,
    Layout,
    Table,
    Tabs,
    Typography,
  } from "@appwrite.io/pink-svelte";

  let {
    selectedLog,
    product,
  }: {
    selectedLog: Models.Execution;
    product: "site" | "function";
  } = $props();

  let requestTab: "parameters" | "headers" = $state("parameters");

  const href =
    product === "site"
      ? "https://appwrite.io/docs/products/sites/logs#log-details"
      : "https://appwrite.io/docs/products/functions/develop#logging";

  // Make parameters reactive to selectedLog changes
  let parameters = $derived.by(() => {
    try {
      // Add dummy base URL to parse relative paths
      const url = new URL(selectedLog.requestPath, "http://dummy.local");
      if (url.search) {
        return Array.from(url.searchParams.entries()).map(([name, value]) => ({
          name,
          value: decodeURIComponent(value),
        }));
      }
      return [];
    } catch (error) {
      return [];
    }
  });

  // Update requestTab when parameters or selectedLog changes
  $effect(() => {
    if (parameters?.length) {
      requestTab = "parameters";
    } else if (selectedLog.requestHeaders?.length) {
      requestTab = "headers";
    }
  });
</script>

<Layout.Stack>
  <Layout.Stack gap="none">
    <Tabs.Root variant="secondary" let:root>
      <Tabs.Item.Button
        {root}
        active={requestTab === "parameters"}
        on:click={() => (requestTab = "parameters")}
      >
        Parameters
        <Badge
          variant="secondary"
          size="s"
          content={parameters?.length?.toString()}
        />
      </Tabs.Item.Button>
      <Tabs.Item.Button
        {root}
        active={requestTab === "headers"}
        on:click={() => (requestTab = "headers")}
      >
        Headers
        <Badge
          variant="secondary"
          size="s"
          content={selectedLog?.requestHeaders?.length?.toString()}
        />
      </Tabs.Item.Button>
    </Tabs.Root>
    <Divider />
  </Layout.Stack>
  {#if requestTab === "parameters"}
    {#if parameters?.length}
      <Table.Root
        columns={[
          {
            id: "key",
            width: 200,
          },
          {
            id: "value",
          },
        ]}
        let:root
      >
        <svelte:fragment slot="header" let:root>
          <Table.Header.Cell {root}>Key</Table.Header.Cell>
          <Table.Header.Cell {root}>Value</Table.Header.Cell>
        </svelte:fragment>
        {#each parameters as parameter}
          <Table.Row.Base {root}>
            <Table.Cell {root}>{parameter.name}</Table.Cell>
            <Table.Cell {root}>{parameter.value}</Table.Cell>
          </Table.Row.Base>
        {/each}
      </Table.Root>
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No parameters found.</Typography.Code>
      </Card>
    {/if}
  {:else if requestTab === "headers"}
    {#if selectedLog.requestHeaders?.length}
      <Table.Root
        columns={[
          {
            id: "key",
            width: 200,
          },
          {
            id: "value",
          },
        ]}
        let:root
      >
        <svelte:fragment slot="header" let:root>
          <Table.Header.Cell {root}>Key</Table.Header.Cell>
          <Table.Header.Cell {root}>Value</Table.Header.Cell>
        </svelte:fragment>
        {#each selectedLog.requestHeaders as request}
          <Table.Row.Base {root}>
            <Table.Cell {root}>{request.name}</Table.Cell>
            <Table.Cell {root}>{request.value}</Table.Cell>
          </Table.Row.Base>
        {/each}
      </Table.Root>

      <Input.Helper state="default">
        <span>
          Missing headers? Check the
          <Link variant="muted" {href} external>docs</Link> to see the supported
          data and how to log it.
        </span>
      </Input.Helper>
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No headers found.</Typography.Code>
      </Card>
    {/if}
  {/if}
</Layout.Stack>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Card } from "$lib/components";
  import { Link } from "$lib/elements";
  import type { Models } from "@appwrite.io/console";
  import {
    Badge,
    Divider,
    Input,
    Layout,
    Table,
    Tabs,
    Typography,
  } from "@appwrite.io/pink-svelte";

  let {
    selectedLog,
    product,
  }: {
    selectedLog: Models.Execution;
    product: "site" | "function";
  } = $props();

  let requestTab: "parameters" | "headers" = $state("parameters");

  const href =
    product === "site"
      ? "https://appwrite.io/docs/products/sites/logs#log-details"
      : "https://appwrite.io/docs/products/functions/develop#logging";

  // Make parameters reactive to selectedLog changes
  let parameters = $derived.by(() => {
    try {
      // Add dummy base URL to parse relative paths
      const url = new URL(selectedLog.requestPath, "http://dummy.local");
      if (url.search) {
        return Array.from(url.searchParams.entries()).map(([name, value]) => ({
          name,
          value: decodeURIComponent(value),
        }));
      }
      return [];
    } catch (error) {
      return [];
    }
  });

  // Update requestTab when parameters or selectedLog changes
  $effect(() => {
    if (parameters?.length) {
      requestTab = "parameters";
    } else if (selectedLog.requestHeaders?.length) {
      requestTab = "headers";
    }
  });
</script>

<Layout.Stack>
  <Layout.Stack gap="none">
    <Tabs.Root variant="secondary" let:root>
      <Tabs.Item.Button
        {root}
        active={requestTab === "parameters"}
        on:click={() => (requestTab = "parameters")}
      >
        Parameters
        <Badge
          variant="secondary"
          size="s"
          content={parameters?.length?.toString()}
        />
      </Tabs.Item.Button>
      <Tabs.Item.Button
        {root}
        active={requestTab === "headers"}
        on:click={() => (requestTab = "headers")}
      >
        Headers <Badge
          variant="secondary"
          size="s"
          content={selectedLog?.requestHeaders?.length?.toString()}
        />
      </Tabs.Item.Button>
    </Tabs.Root>
    <Divider />
  </Layout.Stack>
  {#if requestTab === "parameters"}
    {#if parameters?.length}
      <Table.Root
        columns={[
          {
            id: "key",
            width: 200,
          },
          {
            id: "value",
          },
        ]}
        let:root
      >
        <svelte:fragment slot="header" let:root>
          <Table.Header.Cell {root}>Key</Table.Header.Cell>
          <Table.Header.Cell {root}>Value</Table.Header.Cell>
        </svelte:fragment>
        {#each parameters as parameter}
          <Table.Row.Base {root}>
            <Table.Cell {root}>{parameter.name}</Table.Cell>
            <Table.Cell {root}>{parameter.value}</Table.Cell>
          </Table.Row.Base>
        {/each}
      </Table.Root>
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No parameters found.</Typography.Code>
      </Card>
    {/if}
  {:else if requestTab === "headers"}
    {#if selectedLog.requestHeaders?.length}
      <Table.Root
        columns={[
          {
            id: "key",
            width: 200,
          },
          {
            id: "value",
          },
        ]}
        let:root
      >
        <svelte:fragment slot="header" let:root>
          <Table.Header.Cell {root}>Key</Table.Header.Cell>
          <Table.Header.Cell {root}>Value</Table.Header.Cell>
        </svelte:fragment>
        {#each selectedLog.requestHeaders as request}
          <Table.Row.Base {root}>
            <Table.Cell {root}>{request.name}</Table.Cell>
            <Table.Cell {root}>{request.value}</Table.Cell>
          </Table.Row.Base>
        {/each}
      </Table.Root>

      <Input.Helper state="default">
        <span>
          Missing headers? Check the <Link variant="muted" {href} external>
            docs
          </Link> to see the supported data and how to log it.
        </span>
      </Input.Helper>
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No headers found.</Typography.Code>
      </Card>
    {/if}
  {/if}
</Layout.Stack>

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
@@ -53,9 +53,10 @@
         Parameters
         <Badge variant="secondary" size="s" content={parameters?.length?.toString()} />
       </Tabs.Item.Button>
       <Tabs.Item.Button {root} active={requestTab === 'headers'} on:click={() => (requestTab = 'headers')}>
-        Headers <Badge variant="secondary" size="s" content={selectedLog?.requestHeaders?.length?.toString()} />
+        Headers
+        <Badge variant="secondary" size="s" content={selectedLog?.requestHeaders?.length?.toString()} />
       </Tabs.Item.Button>
     </Tabs.Root>
     <Divider />
   </Layout.Stack>
@@ -114,10 +115,11 @@
       </Table.Root>
 
       <Input.Helper state="default">
         <span>
-          Missing headers? Check the <Link variant="muted" {href} external>docs</Link> to see the supported data and how to
-          log it.
+          Missing headers? Check the
+          <Link variant="muted" {href} external>docs</Link>
+          to see the supported data and how to log it.
         </span>
       </Input.Helper>
     {:else}
       <Card padding="xs" radius="s">

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Card } from '$lib/components';
  import { Link } from '$lib/elements';
  import type { Models } from '@appwrite.io/console';
  import { Badge, Divider, Input, Layout, Table, Tabs, Typography } from '@appwrite.io/pink-svelte';

  let {
    selectedLog,
    product,
  }: {
    selectedLog: Models.Execution;
    product: 'site' | 'function';
  } = $props();

  let requestTab: 'parameters' | 'headers' = $state('parameters');

  const href =
    product === 'site'
      ? 'https://appwrite.io/docs/products/sites/logs#log-details'
      : 'https://appwrite.io/docs/products/functions/develop#logging';

  // Make parameters reactive to selectedLog changes
  let parameters = $derived.by(() => {
    try {
      // Add dummy base URL to parse relative paths
      const url = new URL(selectedLog.requestPath, 'http://dummy.local');
      if (url.search) {
        return Array.from(url.searchParams.entries()).map(([name, value]) => ({
          name,
          value: decodeURIComponent(value),
        }));
      }
      return [];
    } catch (error) {
      return [];
    }
  });

  // Update requestTab when parameters or selectedLog changes
  $effect(() => {
    if (parameters?.length) {
      requestTab = 'parameters';
    } else if (selectedLog.requestHeaders?.length) {
      requestTab = 'headers';
    }
  });
</script>

<Layout.Stack>
  <Layout.Stack gap="none">
    <Tabs.Root variant="secondary" let:root>
      <Tabs.Item.Button {root} active={requestTab === 'parameters'} on:click={() => (requestTab = 'parameters')}>
        Parameters
        <Badge variant="secondary" size="s" content={parameters?.length?.toString()} />
      </Tabs.Item.Button>
      <Tabs.Item.Button {root} active={requestTab === 'headers'} on:click={() => (requestTab = 'headers')}>
        Headers
        <Badge variant="secondary" size="s" content={selectedLog?.requestHeaders?.length?.toString()} />
      </Tabs.Item.Button>
    </Tabs.Root>
    <Divider />
  </Layout.Stack>
  {#if requestTab === 'parameters'}
    {#if parameters?.length}
      <Table.Root
        columns={[
          {
            id: 'key',
            width: 200,
          },
          {
            id: 'value',
          },
        ]}
        let:root>
        <svelte:fragment slot="header" let:root>
          <Table.Header.Cell {root}>Key</Table.Header.Cell>
          <Table.Header.Cell {root}>Value</Table.Header.Cell>
        </svelte:fragment>
        {#each parameters as parameter}
          <Table.Row.Base {root}>
            <Table.Cell {root}>{parameter.name}</Table.Cell>
            <Table.Cell {root}>{parameter.value}</Table.Cell>
          </Table.Row.Base>
        {/each}
      </Table.Root>
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No parameters found.</Typography.Code>
      </Card>
    {/if}
  {:else if requestTab === 'headers'}
    {#if selectedLog.requestHeaders?.length}
      <Table.Root
        columns={[
          {
            id: 'key',
            width: 200,
          },
          {
            id: 'value',
          },
        ]}
        let:root>
        <svelte:fragment slot="header" let:root>
          <Table.Header.Cell {root}>Key</Table.Header.Cell>
          <Table.Header.Cell {root}>Value</Table.Header.Cell>
        </svelte:fragment>
        {#each selectedLog.requestHeaders as request}
          <Table.Row.Base {root}>
            <Table.Cell {root}>{request.name}</Table.Cell>
            <Table.Cell {root}>{request.value}</Table.Cell>
          </Table.Row.Base>
        {/each}
      </Table.Root>

      <Input.Helper state="default">
        <span>
          Missing headers? Check the
          <Link variant="muted" {href} external>docs</Link>
          to see the supported data and how to log it.
        </span>
      </Input.Helper>
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No headers found.</Typography.Code>
      </Card>
    {/if}
  {/if}
</Layout.Stack>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Card } from '$lib/components';
  import { Link } from '$lib/elements';
  import type { Models } from '@appwrite.io/console';
  import { Badge, Divider, Input, Layout, Table, Tabs, Typography } from '@appwrite.io/pink-svelte';

  let {
    selectedLog,
    product,
  }: {
    selectedLog: Models.Execution;
    product: 'site' | 'function';
  } = $props();

  let requestTab: 'parameters' | 'headers' = $state('parameters');

  const href =
    product === 'site'
      ? 'https://appwrite.io/docs/products/sites/logs#log-details'
      : 'https://appwrite.io/docs/products/functions/develop#logging';

  // Make parameters reactive to selectedLog changes
  let parameters = $derived.by(() => {
    try {
      // Add dummy base URL to parse relative paths
      const url = new URL(selectedLog.requestPath, 'http://dummy.local');
      if (url.search) {
        return Array.from(url.searchParams.entries()).map(([name, value]) => ({
          name,
          value: decodeURIComponent(value),
        }));
      }
      return [];
    } catch (error) {
      return [];
    }
  });

  // Update requestTab when parameters or selectedLog changes
  $effect(() => {
    if (parameters?.length) {
      requestTab = 'parameters';
    } else if (selectedLog.requestHeaders?.length) {
      requestTab = 'headers';
    }
  });
</script>

<Layout.Stack>
  <Layout.Stack gap="none">
    <Tabs.Root variant="secondary" let:root>
      <Tabs.Item.Button {root} active={requestTab === 'parameters'} on:click={() => (requestTab = 'parameters')}>
        Parameters
        <Badge variant="secondary" size="s" content={parameters?.length?.toString()} />
      </Tabs.Item.Button>
      <Tabs.Item.Button {root} active={requestTab === 'headers'} on:click={() => (requestTab = 'headers')}>
        Headers <Badge variant="secondary" size="s" content={selectedLog?.requestHeaders?.length?.toString()} />
      </Tabs.Item.Button>
    </Tabs.Root>
    <Divider />
  </Layout.Stack>
  {#if requestTab === 'parameters'}
    {#if parameters?.length}
      <Table.Root
        columns={[
          {
            id: 'key',
            width: 200,
          },
          {
            id: 'value',
          },
        ]}
        let:root>
        <svelte:fragment slot="header" let:root>
          <Table.Header.Cell {root}>Key</Table.Header.Cell>
          <Table.Header.Cell {root}>Value</Table.Header.Cell>
        </svelte:fragment>
        {#each parameters as parameter}
          <Table.Row.Base {root}>
            <Table.Cell {root}>{parameter.name}</Table.Cell>
            <Table.Cell {root}>{parameter.value}</Table.Cell>
          </Table.Row.Base>
        {/each}
      </Table.Root>
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No parameters found.</Typography.Code>
      </Card>
    {/if}
  {:else if requestTab === 'headers'}
    {#if selectedLog.requestHeaders?.length}
      <Table.Root
        columns={[
          {
            id: 'key',
            width: 200,
          },
          {
            id: 'value',
          },
        ]}
        let:root>
        <svelte:fragment slot="header" let:root>
          <Table.Header.Cell {root}>Key</Table.Header.Cell>
          <Table.Header.Cell {root}>Value</Table.Header.Cell>
        </svelte:fragment>
        {#each selectedLog.requestHeaders as request}
          <Table.Row.Base {root}>
            <Table.Cell {root}>{request.name}</Table.Cell>
            <Table.Cell {root}>{request.value}</Table.Cell>
          </Table.Row.Base>
        {/each}
      </Table.Root>

      <Input.Helper state="default">
        <span>
          Missing headers? Check the <Link variant="muted" {href} external>docs</Link> to see the supported data and how to
          log it.
        </span>
      </Input.Helper>
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No headers found.</Typography.Code>
      </Card>
    {/if}
  {/if}
</Layout.Stack>

`````
