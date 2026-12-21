# externals/appwrite-console/logs/logsResponse.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -65,9 +65,10 @@
         {root}
         active={responseTab === "headers"}
         on:click={() => (responseTab = "headers")}
       >
-        Headers <Badge
+        Headers
+        <Badge
           variant="secondary"
           size="s"
           content={selectedLog?.responseHeaders?.length?.toString()}
         />
@@ -132,11 +133,11 @@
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
@@ -149,12 +150,11 @@
     {:else}
       <Card padding="xs" radius="s">
         <Typography.Text>
           Body data is not captured by Appwrite for your user's security and
-          privacy. To display body data in the Logs tab, use <InlineCode
-            code="context.log()"
-            size="s"
-          />. <Link external {href} variant="muted">Learn more</Link>.
+          privacy. To display body data in the Logs tab, use
+          <InlineCode code="context.log()" size="s" />.
+          <Link external {href} variant="muted">Learn more</Link>.
         </Typography.Text>
       </Card>
     {/if}
   {/if}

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
    InlineCode,
    Input,
    Layout,
    Logs,
    Table,
    Tabs,
    Typography,
  } from "@appwrite.io/pink-svelte";
  import { onMount } from "svelte";
  import LoggingAlert from "./loggingAlert.svelte";

  let {
    selectedLog,
    product,
    logging,
  }: {
    selectedLog: Models.Execution;
    product: "site" | "function";
    logging: boolean;
  } = $props();

  let responseTab: "logs" | "errors" | "headers" | "body" = $state("logs");

  const href =
    product === "site"
      ? "https://appwrite.io/docs/products/sites/logs#log-details"
      : "https://appwrite.io/docs/products/functions/develop#logging";

  onMount(() => {
    if (selectedLog?.errors) {
      responseTab = "errors";
    } else if (selectedLog?.logs) {
      responseTab = "logs";
    } else if (selectedLog.requestHeaders?.length) {
      responseTab = "headers";
    }
  });
</script>

<Layout.Stack>
  <Layout.Stack gap="none">
    <Tabs.Root variant="secondary" let:root>
      <Tabs.Item.Button
        {root}
        active={responseTab === "logs"}
        on:click={() => (responseTab = "logs")}
      >
        Logs
      </Tabs.Item.Button>
      <Tabs.Item.Button
        {root}
        active={responseTab === "errors"}
        on:click={() => (responseTab = "errors")}
      >
        Errors
      </Tabs.Item.Button>
      <Tabs.Item.Button
        {root}
        active={responseTab === "headers"}
        on:click={() => (responseTab = "headers")}
      >
        Headers
        <Badge
          variant="secondary"
          size="s"
          content={selectedLog?.responseHeaders?.length?.toString()}
        />
      </Tabs.Item.Button>
      {#if product !== "site"}
        <Tabs.Item.Button
          {root}
          active={responseTab === "body"}
          on:click={() => (responseTab = "body")}
        >
          Body
        </Tabs.Item.Button>
      {/if}
    </Tabs.Root>
    <Divider />
  </Layout.Stack>

  {#if responseTab === "logs"}
    {#if selectedLog.logs}
      <Logs logs={selectedLog.logs} />
    {:else if !logging}
      <LoggingAlert {product} />
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No logs found.</Typography.Code>
      </Card>
    {/if}
  {:else if responseTab === "errors"}
    {#if selectedLog.errors}
      <Logs logs={selectedLog.errors} />
    {:else if !logging}
      <LoggingAlert {product} />
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No errors found.</Typography.Code>
      </Card>
    {/if}
  {:else if responseTab === "headers"}
    {#if selectedLog.responseHeaders?.length}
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
        {#each selectedLog.responseHeaders as request}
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
  {:else if responseTab === "body"}
    {#if selectedLog.responseBody}
      <Logs logs={selectedLog.responseBody} />
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Text>
          Body data is not captured by Appwrite for your user's security and
          privacy. To display body data in the Logs tab, use
          <InlineCode code="context.log()" size="s" />.
          <Link external {href} variant="muted">Learn more</Link>.
        </Typography.Text>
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
    InlineCode,
    Input,
    Layout,
    Logs,
    Table,
    Tabs,
    Typography,
  } from "@appwrite.io/pink-svelte";
  import { onMount } from "svelte";
  import LoggingAlert from "./loggingAlert.svelte";

  let {
    selectedLog,
    product,
    logging,
  }: {
    selectedLog: Models.Execution;
    product: "site" | "function";
    logging: boolean;
  } = $props();

  let responseTab: "logs" | "errors" | "headers" | "body" = $state("logs");

  const href =
    product === "site"
      ? "https://appwrite.io/docs/products/sites/logs#log-details"
      : "https://appwrite.io/docs/products/functions/develop#logging";

  onMount(() => {
    if (selectedLog?.errors) {
      responseTab = "errors";
    } else if (selectedLog?.logs) {
      responseTab = "logs";
    } else if (selectedLog.requestHeaders?.length) {
      responseTab = "headers";
    }
  });
</script>

<Layout.Stack>
  <Layout.Stack gap="none">
    <Tabs.Root variant="secondary" let:root>
      <Tabs.Item.Button
        {root}
        active={responseTab === "logs"}
        on:click={() => (responseTab = "logs")}
      >
        Logs
      </Tabs.Item.Button>
      <Tabs.Item.Button
        {root}
        active={responseTab === "errors"}
        on:click={() => (responseTab = "errors")}
      >
        Errors
      </Tabs.Item.Button>
      <Tabs.Item.Button
        {root}
        active={responseTab === "headers"}
        on:click={() => (responseTab = "headers")}
      >
        Headers <Badge
          variant="secondary"
          size="s"
          content={selectedLog?.responseHeaders?.length?.toString()}
        />
      </Tabs.Item.Button>
      {#if product !== "site"}
        <Tabs.Item.Button
          {root}
          active={responseTab === "body"}
          on:click={() => (responseTab = "body")}
        >
          Body
        </Tabs.Item.Button>
      {/if}
    </Tabs.Root>
    <Divider />
  </Layout.Stack>

  {#if responseTab === "logs"}
    {#if selectedLog.logs}
      <Logs logs={selectedLog.logs} />
    {:else if !logging}
      <LoggingAlert {product} />
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No logs found.</Typography.Code>
      </Card>
    {/if}
  {:else if responseTab === "errors"}
    {#if selectedLog.errors}
      <Logs logs={selectedLog.errors} />
    {:else if !logging}
      <LoggingAlert {product} />
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No errors found.</Typography.Code>
      </Card>
    {/if}
  {:else if responseTab === "headers"}
    {#if selectedLog.responseHeaders?.length}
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
        {#each selectedLog.responseHeaders as request}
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
  {:else if responseTab === "body"}
    {#if selectedLog.responseBody}
      <Logs logs={selectedLog.responseBody} />
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Text>
          Body data is not captured by Appwrite for your user's security and
          privacy. To display body data in the Logs tab, use <InlineCode
            code="context.log()"
            size="s"
          />. <Link external {href} variant="muted">Learn more</Link>.
        </Typography.Text>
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
@@ -43,9 +43,10 @@
       <Tabs.Item.Button {root} active={responseTab === 'errors'} on:click={() => (responseTab = 'errors')}>
         Errors
       </Tabs.Item.Button>
       <Tabs.Item.Button {root} active={responseTab === 'headers'} on:click={() => (responseTab = 'headers')}>
-        Headers <Badge variant="secondary" size="s" content={selectedLog?.responseHeaders?.length?.toString()} />
+        Headers
+        <Badge variant="secondary" size="s" content={selectedLog?.responseHeaders?.length?.toString()} />
       </Tabs.Item.Button>
       {#if product !== 'site'}
         <Tabs.Item.Button {root} active={responseTab === 'body'} on:click={() => (responseTab = 'body')}>
           Body
@@ -101,10 +102,11 @@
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
@@ -117,11 +119,13 @@
     {:else}
       <Card padding="xs" radius="s">
         <Typography.Text>
           Body data is not captured by Appwrite for your user's security and privacy. To display body data in the Logs
-          tab, use <InlineCode code="context.log()" size="s" />. <Link external {href} variant="muted">
-            Learn more
-          </Link>.
+          tab, use
+          <InlineCode code="context.log()" size="s" />
+          .
+          <Link external {href} variant="muted">Learn more</Link>
+          .
         </Typography.Text>
       </Card>
     {/if}
   {/if}

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Card } from '$lib/components';
  import { Link } from '$lib/elements';
  import type { Models } from '@appwrite.io/console';
  import { Badge, Divider, InlineCode, Input, Layout, Logs, Table, Tabs, Typography } from '@appwrite.io/pink-svelte';
  import { onMount } from 'svelte';
  import LoggingAlert from './loggingAlert.svelte';

  let {
    selectedLog,
    product,
    logging,
  }: {
    selectedLog: Models.Execution;
    product: 'site' | 'function';
    logging: boolean;
  } = $props();

  let responseTab: 'logs' | 'errors' | 'headers' | 'body' = $state('logs');

  const href =
    product === 'site'
      ? 'https://appwrite.io/docs/products/sites/logs#log-details'
      : 'https://appwrite.io/docs/products/functions/develop#logging';

  onMount(() => {
    if (selectedLog?.errors) {
      responseTab = 'errors';
    } else if (selectedLog?.logs) {
      responseTab = 'logs';
    } else if (selectedLog.requestHeaders?.length) {
      responseTab = 'headers';
    }
  });
</script>

<Layout.Stack>
  <Layout.Stack gap="none">
    <Tabs.Root variant="secondary" let:root>
      <Tabs.Item.Button {root} active={responseTab === 'logs'} on:click={() => (responseTab = 'logs')}>
        Logs
      </Tabs.Item.Button>
      <Tabs.Item.Button {root} active={responseTab === 'errors'} on:click={() => (responseTab = 'errors')}>
        Errors
      </Tabs.Item.Button>
      <Tabs.Item.Button {root} active={responseTab === 'headers'} on:click={() => (responseTab = 'headers')}>
        Headers
        <Badge variant="secondary" size="s" content={selectedLog?.responseHeaders?.length?.toString()} />
      </Tabs.Item.Button>
      {#if product !== 'site'}
        <Tabs.Item.Button {root} active={responseTab === 'body'} on:click={() => (responseTab = 'body')}>
          Body
        </Tabs.Item.Button>
      {/if}
    </Tabs.Root>
    <Divider />
  </Layout.Stack>

  {#if responseTab === 'logs'}
    {#if selectedLog.logs}
      <Logs logs={selectedLog.logs} />
    {:else if !logging}
      <LoggingAlert {product} />
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No logs found.</Typography.Code>
      </Card>
    {/if}
  {:else if responseTab === 'errors'}
    {#if selectedLog.errors}
      <Logs logs={selectedLog.errors} />
    {:else if !logging}
      <LoggingAlert {product} />
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No errors found.</Typography.Code>
      </Card>
    {/if}
  {:else if responseTab === 'headers'}
    {#if selectedLog.responseHeaders?.length}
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
        {#each selectedLog.responseHeaders as request}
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
  {:else if responseTab === 'body'}
    {#if selectedLog.responseBody}
      <Logs logs={selectedLog.responseBody} />
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Text>
          Body data is not captured by Appwrite for your user's security and privacy. To display body data in the Logs
          tab, use
          <InlineCode code="context.log()" size="s" />
          .
          <Link external {href} variant="muted">Learn more</Link>
          .
        </Typography.Text>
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
  import { Badge, Divider, InlineCode, Input, Layout, Logs, Table, Tabs, Typography } from '@appwrite.io/pink-svelte';
  import { onMount } from 'svelte';
  import LoggingAlert from './loggingAlert.svelte';

  let {
    selectedLog,
    product,
    logging,
  }: {
    selectedLog: Models.Execution;
    product: 'site' | 'function';
    logging: boolean;
  } = $props();

  let responseTab: 'logs' | 'errors' | 'headers' | 'body' = $state('logs');

  const href =
    product === 'site'
      ? 'https://appwrite.io/docs/products/sites/logs#log-details'
      : 'https://appwrite.io/docs/products/functions/develop#logging';

  onMount(() => {
    if (selectedLog?.errors) {
      responseTab = 'errors';
    } else if (selectedLog?.logs) {
      responseTab = 'logs';
    } else if (selectedLog.requestHeaders?.length) {
      responseTab = 'headers';
    }
  });
</script>

<Layout.Stack>
  <Layout.Stack gap="none">
    <Tabs.Root variant="secondary" let:root>
      <Tabs.Item.Button {root} active={responseTab === 'logs'} on:click={() => (responseTab = 'logs')}>
        Logs
      </Tabs.Item.Button>
      <Tabs.Item.Button {root} active={responseTab === 'errors'} on:click={() => (responseTab = 'errors')}>
        Errors
      </Tabs.Item.Button>
      <Tabs.Item.Button {root} active={responseTab === 'headers'} on:click={() => (responseTab = 'headers')}>
        Headers <Badge variant="secondary" size="s" content={selectedLog?.responseHeaders?.length?.toString()} />
      </Tabs.Item.Button>
      {#if product !== 'site'}
        <Tabs.Item.Button {root} active={responseTab === 'body'} on:click={() => (responseTab = 'body')}>
          Body
        </Tabs.Item.Button>
      {/if}
    </Tabs.Root>
    <Divider />
  </Layout.Stack>

  {#if responseTab === 'logs'}
    {#if selectedLog.logs}
      <Logs logs={selectedLog.logs} />
    {:else if !logging}
      <LoggingAlert {product} />
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No logs found.</Typography.Code>
      </Card>
    {/if}
  {:else if responseTab === 'errors'}
    {#if selectedLog.errors}
      <Logs logs={selectedLog.errors} />
    {:else if !logging}
      <LoggingAlert {product} />
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Code>No errors found.</Typography.Code>
      </Card>
    {/if}
  {:else if responseTab === 'headers'}
    {#if selectedLog.responseHeaders?.length}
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
        {#each selectedLog.responseHeaders as request}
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
  {:else if responseTab === 'body'}
    {#if selectedLog.responseBody}
      <Logs logs={selectedLog.responseBody} />
    {:else}
      <Card padding="xs" radius="s">
        <Typography.Text>
          Body data is not captured by Appwrite for your user's security and privacy. To display body data in the Logs
          tab, use <InlineCode code="context.log()" size="s" />. <Link external {href} variant="muted">
            Learn more
          </Link>.
        </Typography.Text>
      </Card>
    {/if}
  {/if}
</Layout.Stack>

`````
