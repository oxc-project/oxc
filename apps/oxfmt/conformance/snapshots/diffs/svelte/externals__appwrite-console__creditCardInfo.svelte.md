# externals/appwrite-console/creditCardInfo.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -18,11 +18,9 @@
     {/if}
   </Layout.Stack>
 </Table.Cell>
 <Table.Cell column="name" {root}>{paymentMethod?.name}</Table.Cell>
-<Table.Cell column="expiry" {root}>
-  {paymentMethod?.expiryMonth}/{paymentMethod?.expiryYear}
-</Table.Cell>
+<Table.Cell column="expiry" {root}>{paymentMethod?.expiryMonth}/{paymentMethod?.expiryYear}</Table.Cell>
 <Table.Cell column="status" {root}>
   {#if paymentMethod?.lastError || paymentMethod?.expired}
     <Popover let:toggle>
       <Layout.Stack gap="xs" direction="row">

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import type { Models } from '@appwrite.io/console';
  import type { TableRootProp } from '$lib/helpers/types';
  import CreditCardBrandImage from './creditCardBrandImage.svelte';
  import { Badge, Layout, Link, Popover, Table } from '@appwrite.io/pink-svelte';

  export let root: TableRootProp;
  export let isBackup: boolean = false;
  export let paymentMethod: Models.PaymentMethod;
</script>

<Table.Cell column="cc" {root}>
  <Layout.Stack direction="row" alignItems="center" gap="s">
    <CreditCardBrandImage brand={paymentMethod?.brand} />
    <span>ending in {paymentMethod?.last4}</span>
    {#if isBackup}
      <Badge variant="secondary" content="Backup" />
    {/if}
  </Layout.Stack>
</Table.Cell>
<Table.Cell column="name" {root}>{paymentMethod?.name}</Table.Cell>
<Table.Cell column="expiry" {root}>{paymentMethod?.expiryMonth}/{paymentMethod?.expiryYear}</Table.Cell>
<Table.Cell column="status" {root}>
  {#if paymentMethod?.lastError || paymentMethod?.expired}
    <Popover let:toggle>
      <Layout.Stack gap="xs" direction="row">
        <Badge variant="secondary" type="error" content="Failed" />
        <Link.Button on:click={toggle}>Details</Link.Button>
      </Layout.Stack>
      <svelte:fragment slot="tooltip">
        {#if paymentMethod?.expired}
          This payment method has expired
        {/if}
        {#if paymentMethod?.lastError}
          {paymentMethod.lastError}
        {/if}
      </svelte:fragment>
    </Popover>
  {/if}
</Table.Cell>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import type { Models } from '@appwrite.io/console';
  import type { TableRootProp } from '$lib/helpers/types';
  import CreditCardBrandImage from './creditCardBrandImage.svelte';
  import { Badge, Layout, Link, Popover, Table } from '@appwrite.io/pink-svelte';

  export let root: TableRootProp;
  export let isBackup: boolean = false;
  export let paymentMethod: Models.PaymentMethod;
</script>

<Table.Cell column="cc" {root}>
  <Layout.Stack direction="row" alignItems="center" gap="s">
    <CreditCardBrandImage brand={paymentMethod?.brand} />
    <span>ending in {paymentMethod?.last4}</span>
    {#if isBackup}
      <Badge variant="secondary" content="Backup" />
    {/if}
  </Layout.Stack>
</Table.Cell>
<Table.Cell column="name" {root}>{paymentMethod?.name}</Table.Cell>
<Table.Cell column="expiry" {root}>
  {paymentMethod?.expiryMonth}/{paymentMethod?.expiryYear}
</Table.Cell>
<Table.Cell column="status" {root}>
  {#if paymentMethod?.lastError || paymentMethod?.expired}
    <Popover let:toggle>
      <Layout.Stack gap="xs" direction="row">
        <Badge variant="secondary" type="error" content="Failed" />
        <Link.Button on:click={toggle}>Details</Link.Button>
      </Layout.Stack>
      <svelte:fragment slot="tooltip">
        {#if paymentMethod?.expired}
          This payment method has expired
        {/if}
        {#if paymentMethod?.lastError}
          {paymentMethod.lastError}
        {/if}
      </svelte:fragment>
    </Popover>
  {/if}
</Table.Cell>

`````
