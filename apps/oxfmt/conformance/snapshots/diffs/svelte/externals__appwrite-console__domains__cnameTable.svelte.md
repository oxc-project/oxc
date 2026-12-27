# externals/appwrite-console/domains/cnameTable.svelte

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
   </Table.Root>
   <Layout.Stack gap="s" direction="row" alignItems="center">
     <Icon icon={IconInfo} size="s" color="--fgcolor-neutral-secondary" />
     <Typography.Text variant="m-400" color="--fgcolor-neutral-secondary">
-      A list of all domain providers and their DNS setting is available <Link
+      A list of all domain providers and their DNS setting is available
+      <Link
         variant="muted"
         external
         href="https://appwrite.io/docs/advanced/platform/custom-domains"
       >

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Link } from "$lib/elements";
  import { IconInfo } from "@appwrite.io/pink-icons-svelte";
  import {
    Badge,
    Layout,
    Typography,
    Table,
    Icon,
    InteractiveText,
  } from "@appwrite.io/pink-svelte";
  import { regionalConsoleVariables } from "$routes/(console)/project-[region]-[project]/store";

  export let domain: string;
  export let verified = undefined;

  let subdomain = domain.split(".").slice(0, -2).join(".");
</script>

<Layout.Stack gap="xl">
  <Layout.Stack gap="s">
    <Layout.Stack gap="s" direction="row" alignItems="center">
      <Typography.Text variant="l-500" color="--fgcolor-neutral-primary">
        {domain}
      </Typography.Text>
      {#if verified === true}
        <Badge
          variant="secondary"
          type="success"
          size="xs"
          content="Verified"
        />
      {:else if verified === false}
        <Badge
          variant="secondary"
          type="warning"
          size="xs"
          content="Verification failed"
        />
      {/if}
    </Layout.Stack>
    <Typography.Text variant="m-400">
      Add the following record on your DNS provider. Note that DNS changes may
      take time to propagate fully.
    </Typography.Text>
  </Layout.Stack>

  <Table.Root
    class="responsive-table"
    columns={[
      { id: "type", width: { min: 150 } },
      { id: "name", width: { min: 80 } },
      { id: "value", width: { min: 100 } },
    ]}
    let:root
  >
    <svelte:fragment slot="header" let:root>
      <Table.Header.Cell column="type" {root}>Type</Table.Header.Cell>
      <Table.Header.Cell column="name" {root}>Name</Table.Header.Cell>
      <Table.Header.Cell column="value" {root}>Value</Table.Header.Cell>
    </svelte:fragment>
    <Table.Row.Base {root}>
      <Table.Cell column="type" {root}>CNAME</Table.Cell>
      <Table.Cell column="name" {root}>{subdomain}</Table.Cell>
      <Table.Cell column="value" {root}>
        <InteractiveText
          variant="copy"
          isVisible
          text={$regionalConsoleVariables._APP_DOMAIN_TARGET_CNAME}
        />
      </Table.Cell>
    </Table.Row.Base>
  </Table.Root>
  <Layout.Stack gap="s" direction="row" alignItems="center">
    <Icon icon={IconInfo} size="s" color="--fgcolor-neutral-secondary" />
    <Typography.Text variant="m-400" color="--fgcolor-neutral-secondary">
      A list of all domain providers and their DNS setting is available
      <Link
        variant="muted"
        external
        href="https://appwrite.io/docs/advanced/platform/custom-domains"
      >
        here
      </Link>.
    </Typography.Text>
  </Layout.Stack>
</Layout.Stack>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Link } from "$lib/elements";
  import { IconInfo } from "@appwrite.io/pink-icons-svelte";
  import {
    Badge,
    Layout,
    Typography,
    Table,
    Icon,
    InteractiveText,
  } from "@appwrite.io/pink-svelte";
  import { regionalConsoleVariables } from "$routes/(console)/project-[region]-[project]/store";

  export let domain: string;
  export let verified = undefined;

  let subdomain = domain.split(".").slice(0, -2).join(".");
</script>

<Layout.Stack gap="xl">
  <Layout.Stack gap="s">
    <Layout.Stack gap="s" direction="row" alignItems="center">
      <Typography.Text variant="l-500" color="--fgcolor-neutral-primary">
        {domain}
      </Typography.Text>
      {#if verified === true}
        <Badge
          variant="secondary"
          type="success"
          size="xs"
          content="Verified"
        />
      {:else if verified === false}
        <Badge
          variant="secondary"
          type="warning"
          size="xs"
          content="Verification failed"
        />
      {/if}
    </Layout.Stack>
    <Typography.Text variant="m-400">
      Add the following record on your DNS provider. Note that DNS changes may
      take time to propagate fully.
    </Typography.Text>
  </Layout.Stack>

  <Table.Root
    class="responsive-table"
    columns={[
      { id: "type", width: { min: 150 } },
      { id: "name", width: { min: 80 } },
      { id: "value", width: { min: 100 } },
    ]}
    let:root
  >
    <svelte:fragment slot="header" let:root>
      <Table.Header.Cell column="type" {root}>Type</Table.Header.Cell>
      <Table.Header.Cell column="name" {root}>Name</Table.Header.Cell>
      <Table.Header.Cell column="value" {root}>Value</Table.Header.Cell>
    </svelte:fragment>
    <Table.Row.Base {root}>
      <Table.Cell column="type" {root}>CNAME</Table.Cell>
      <Table.Cell column="name" {root}>{subdomain}</Table.Cell>
      <Table.Cell column="value" {root}>
        <InteractiveText
          variant="copy"
          isVisible
          text={$regionalConsoleVariables._APP_DOMAIN_TARGET_CNAME}
        />
      </Table.Cell>
    </Table.Row.Base>
  </Table.Root>
  <Layout.Stack gap="s" direction="row" alignItems="center">
    <Icon icon={IconInfo} size="s" color="--fgcolor-neutral-secondary" />
    <Typography.Text variant="m-400" color="--fgcolor-neutral-secondary">
      A list of all domain providers and their DNS setting is available <Link
        variant="muted"
        external
        href="https://appwrite.io/docs/advanced/platform/custom-domains"
      >
        here
      </Link>.
    </Typography.Text>
  </Layout.Stack>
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
@@ -50,13 +50,10 @@
   </Table.Root>
   <Layout.Stack gap="s" direction="row" alignItems="center">
     <Icon icon={IconInfo} size="s" color="--fgcolor-neutral-secondary" />
     <Typography.Text variant="m-400" color="--fgcolor-neutral-secondary">
-      A list of all domain providers and their DNS setting is available <Link
-        variant="muted"
-        external
-        href="https://appwrite.io/docs/advanced/platform/custom-domains">
-        here
-      </Link>.
+      A list of all domain providers and their DNS setting is available
+      <Link variant="muted" external href="https://appwrite.io/docs/advanced/platform/custom-domains">here</Link>
+      .
     </Typography.Text>
   </Layout.Stack>
 </Layout.Stack>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Link } from '$lib/elements';
  import { IconInfo } from '@appwrite.io/pink-icons-svelte';
  import { Badge, Layout, Typography, Table, Icon, InteractiveText } from '@appwrite.io/pink-svelte';
  import { regionalConsoleVariables } from '$routes/(console)/project-[region]-[project]/store';

  export let domain: string;
  export let verified = undefined;

  let subdomain = domain.split('.').slice(0, -2).join('.');
</script>

<Layout.Stack gap="xl">
  <Layout.Stack gap="s">
    <Layout.Stack gap="s" direction="row" alignItems="center">
      <Typography.Text variant="l-500" color="--fgcolor-neutral-primary">
        {domain}
      </Typography.Text>
      {#if verified === true}
        <Badge variant="secondary" type="success" size="xs" content="Verified" />
      {:else if verified === false}
        <Badge variant="secondary" type="warning" size="xs" content="Verification failed" />
      {/if}
    </Layout.Stack>
    <Typography.Text variant="m-400">
      Add the following record on your DNS provider. Note that DNS changes may take time to propagate fully.
    </Typography.Text>
  </Layout.Stack>

  <Table.Root
    class="responsive-table"
    columns={[
      { id: 'type', width: { min: 150 } },
      { id: 'name', width: { min: 80 } },
      { id: 'value', width: { min: 100 } },
    ]}
    let:root>
    <svelte:fragment slot="header" let:root>
      <Table.Header.Cell column="type" {root}>Type</Table.Header.Cell>
      <Table.Header.Cell column="name" {root}>Name</Table.Header.Cell>
      <Table.Header.Cell column="value" {root}>Value</Table.Header.Cell>
    </svelte:fragment>
    <Table.Row.Base {root}>
      <Table.Cell column="type" {root}>CNAME</Table.Cell>
      <Table.Cell column="name" {root}>{subdomain}</Table.Cell>
      <Table.Cell column="value" {root}>
        <InteractiveText variant="copy" isVisible text={$regionalConsoleVariables._APP_DOMAIN_TARGET_CNAME} />
      </Table.Cell>
    </Table.Row.Base>
  </Table.Root>
  <Layout.Stack gap="s" direction="row" alignItems="center">
    <Icon icon={IconInfo} size="s" color="--fgcolor-neutral-secondary" />
    <Typography.Text variant="m-400" color="--fgcolor-neutral-secondary">
      A list of all domain providers and their DNS setting is available
      <Link variant="muted" external href="https://appwrite.io/docs/advanced/platform/custom-domains">here</Link>
      .
    </Typography.Text>
  </Layout.Stack>
</Layout.Stack>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Link } from '$lib/elements';
  import { IconInfo } from '@appwrite.io/pink-icons-svelte';
  import { Badge, Layout, Typography, Table, Icon, InteractiveText } from '@appwrite.io/pink-svelte';
  import { regionalConsoleVariables } from '$routes/(console)/project-[region]-[project]/store';

  export let domain: string;
  export let verified = undefined;

  let subdomain = domain.split('.').slice(0, -2).join('.');
</script>

<Layout.Stack gap="xl">
  <Layout.Stack gap="s">
    <Layout.Stack gap="s" direction="row" alignItems="center">
      <Typography.Text variant="l-500" color="--fgcolor-neutral-primary">
        {domain}
      </Typography.Text>
      {#if verified === true}
        <Badge variant="secondary" type="success" size="xs" content="Verified" />
      {:else if verified === false}
        <Badge variant="secondary" type="warning" size="xs" content="Verification failed" />
      {/if}
    </Layout.Stack>
    <Typography.Text variant="m-400">
      Add the following record on your DNS provider. Note that DNS changes may take time to propagate fully.
    </Typography.Text>
  </Layout.Stack>

  <Table.Root
    class="responsive-table"
    columns={[
      { id: 'type', width: { min: 150 } },
      { id: 'name', width: { min: 80 } },
      { id: 'value', width: { min: 100 } },
    ]}
    let:root>
    <svelte:fragment slot="header" let:root>
      <Table.Header.Cell column="type" {root}>Type</Table.Header.Cell>
      <Table.Header.Cell column="name" {root}>Name</Table.Header.Cell>
      <Table.Header.Cell column="value" {root}>Value</Table.Header.Cell>
    </svelte:fragment>
    <Table.Row.Base {root}>
      <Table.Cell column="type" {root}>CNAME</Table.Cell>
      <Table.Cell column="name" {root}>{subdomain}</Table.Cell>
      <Table.Cell column="value" {root}>
        <InteractiveText variant="copy" isVisible text={$regionalConsoleVariables._APP_DOMAIN_TARGET_CNAME} />
      </Table.Cell>
    </Table.Row.Base>
  </Table.Root>
  <Layout.Stack gap="s" direction="row" alignItems="center">
    <Icon icon={IconInfo} size="s" color="--fgcolor-neutral-secondary" />
    <Typography.Text variant="m-400" color="--fgcolor-neutral-secondary">
      A list of all domain providers and their DNS setting is available <Link
        variant="muted"
        external
        href="https://appwrite.io/docs/advanced/platform/custom-domains">
        here
      </Link>.
    </Typography.Text>
  </Layout.Stack>
</Layout.Stack>

`````
