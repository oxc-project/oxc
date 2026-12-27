# externals/appwrite-console/billing/emptyCardCloud.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -27,11 +27,9 @@
     {@render children()}
   {:else}
     <Layout.Stack alignItems="center">
       <Typography.Text variant="m-600">Upgrade to add {service}</Typography.Text>
-      <Typography.Text>
-        Upgrade to a {proPlanName} plan to add {service} to your organization
-      </Typography.Text>
+      <Typography.Text>Upgrade to a {proPlanName} plan to add {service} to your organization</Typography.Text>
 
       <Button
         secondary
         fullWidthMobile

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Card } from '..';
  import type { Snippet } from 'svelte';
  import { Button } from '$lib/elements/forms';
  import { BillingPlanGroup } from '@appwrite.io/console';
  import { Click, trackEvent } from '$lib/actions/analytics';
  import { Layout, Typography } from '@appwrite.io/pink-svelte';
  import { getBasePlanFromGroup, getChangePlanUrl } from '$lib/stores/billing';

  let {
    service,
    eventSource,
    organizationId = null,
    children = null,
  }: {
    service: string;
    eventSource: string;
    organizationId?: string;
    children?: Snippet;
  } = $props();

  const proPlanName = getBasePlanFromGroup(BillingPlanGroup.Pro).name;
</script>

<Card>
  {#if children}
    {@render children()}
  {:else}
    <Layout.Stack alignItems="center">
      <Typography.Text variant="m-600">Upgrade to add {service}</Typography.Text>
      <Typography.Text>Upgrade to a {proPlanName} plan to add {service} to your organization</Typography.Text>

      <Button
        secondary
        fullWidthMobile
        href={getChangePlanUrl(organizationId)}
        on:click={() => {
          trackEvent(Click.OrganizationClickUpgrade, {
            from: 'button',
            source: eventSource,
          });
        }}>
        Upgrade
      </Button>
    </Layout.Stack>
  {/if}
</Card>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Card } from '..';
  import type { Snippet } from 'svelte';
  import { Button } from '$lib/elements/forms';
  import { BillingPlanGroup } from '@appwrite.io/console';
  import { Click, trackEvent } from '$lib/actions/analytics';
  import { Layout, Typography } from '@appwrite.io/pink-svelte';
  import { getBasePlanFromGroup, getChangePlanUrl } from '$lib/stores/billing';

  let {
    service,
    eventSource,
    organizationId = null,
    children = null,
  }: {
    service: string;
    eventSource: string;
    organizationId?: string;
    children?: Snippet;
  } = $props();

  const proPlanName = getBasePlanFromGroup(BillingPlanGroup.Pro).name;
</script>

<Card>
  {#if children}
    {@render children()}
  {:else}
    <Layout.Stack alignItems="center">
      <Typography.Text variant="m-600">Upgrade to add {service}</Typography.Text>
      <Typography.Text>
        Upgrade to a {proPlanName} plan to add {service} to your organization
      </Typography.Text>

      <Button
        secondary
        fullWidthMobile
        href={getChangePlanUrl(organizationId)}
        on:click={() => {
          trackEvent(Click.OrganizationClickUpgrade, {
            from: 'button',
            source: eventSource,
          });
        }}>
        Upgrade
      </Button>
    </Layout.Stack>
  {/if}
</Card>

`````
