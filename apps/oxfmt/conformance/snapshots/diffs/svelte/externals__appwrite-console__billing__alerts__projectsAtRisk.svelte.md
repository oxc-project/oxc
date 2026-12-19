# externals/appwrite-console/billing/alerts/projectsAtRisk.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -11,14 +11,16 @@
   {@const daysPassed = diffDays(new Date($failedInvoice.dueAt), new Date())}
   <HeaderAlert title="Your projects are at risk">
     <svelte:fragment>
       {#if daysPassed > 30}
-        Your scheduled payment on <b>{toLocaleDate($failedInvoice?.dueAt)}</b> failed.
-        To resume write access of your organization, please update your billing details.
+        Your scheduled payment on
+        <b>{toLocaleDate($failedInvoice?.dueAt)}</b> failed. To resume write
+        access of your organization, please update your billing details.
       {:else}
-        Your scheduled payment on <b>{toLocaleDate($failedInvoice?.dueAt)}</b> failed.
-        Access to paid projects within this organization will be disabled if no action
-        is taken within 30 days.
+        Your scheduled payment on
+        <b>{toLocaleDate($failedInvoice?.dueAt)}</b> failed. Access to paid
+        projects within this organization will be disabled if no action is taken
+        within 30 days.
       {/if}
     </svelte:fragment>
     <svelte:fragment slot="buttons">
       <Button

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { base } from "$app/paths";
  import { page } from "$app/state";
  import { Button } from "$lib/elements/forms";
  import { diffDays, toLocaleDate } from "$lib/helpers/date";
  import { HeaderAlert } from "$lib/layout";
  import { failedInvoice, hideBillingHeaderRoutes } from "$lib/stores/billing";
</script>

{#if $failedInvoice && !hideBillingHeaderRoutes.includes(page.url.pathname)}
  {@const daysPassed = diffDays(new Date($failedInvoice.dueAt), new Date())}
  <HeaderAlert title="Your projects are at risk">
    <svelte:fragment>
      {#if daysPassed > 30}
        Your scheduled payment on
        <b>{toLocaleDate($failedInvoice?.dueAt)}</b> failed. To resume write
        access of your organization, please update your billing details.
      {:else}
        Your scheduled payment on
        <b>{toLocaleDate($failedInvoice?.dueAt)}</b> failed. Access to paid
        projects within this organization will be disabled if no action is taken
        within 30 days.
      {/if}
    </svelte:fragment>
    <svelte:fragment slot="buttons">
      <Button
        href={`${base}/organization-${$failedInvoice?.teamId}/billing#paymentMethods`}
        secondary
        fullWidthMobile
      >
        <span class="text">Update billing details</span>
      </Button>
    </svelte:fragment>
  </HeaderAlert>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { base } from "$app/paths";
  import { page } from "$app/state";
  import { Button } from "$lib/elements/forms";
  import { diffDays, toLocaleDate } from "$lib/helpers/date";
  import { HeaderAlert } from "$lib/layout";
  import { failedInvoice, hideBillingHeaderRoutes } from "$lib/stores/billing";
</script>

{#if $failedInvoice && !hideBillingHeaderRoutes.includes(page.url.pathname)}
  {@const daysPassed = diffDays(new Date($failedInvoice.dueAt), new Date())}
  <HeaderAlert title="Your projects are at risk">
    <svelte:fragment>
      {#if daysPassed > 30}
        Your scheduled payment on <b>{toLocaleDate($failedInvoice?.dueAt)}</b> failed.
        To resume write access of your organization, please update your billing details.
      {:else}
        Your scheduled payment on <b>{toLocaleDate($failedInvoice?.dueAt)}</b> failed.
        Access to paid projects within this organization will be disabled if no action
        is taken within 30 days.
      {/if}
    </svelte:fragment>
    <svelte:fragment slot="buttons">
      <Button
        href={`${base}/organization-${$failedInvoice?.teamId}/billing#paymentMethods`}
        secondary
        fullWidthMobile
      >
        <span class="text">Update billing details</span>
      </Button>
    </svelte:fragment>
  </HeaderAlert>
{/if}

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
@@ -11,12 +11,14 @@
   {@const daysPassed = diffDays(new Date($failedInvoice.dueAt), new Date())}
   <HeaderAlert title="Your projects are at risk">
     <svelte:fragment>
       {#if daysPassed > 30}
-        Your scheduled payment on <b>{toLocaleDate($failedInvoice?.dueAt)}</b>
+        Your scheduled payment on
+        <b>{toLocaleDate($failedInvoice?.dueAt)}</b>
         failed. To resume write access of your organization, please update your billing details.
       {:else}
-        Your scheduled payment on <b>{toLocaleDate($failedInvoice?.dueAt)}</b>
+        Your scheduled payment on
+        <b>{toLocaleDate($failedInvoice?.dueAt)}</b>
         failed. Access to paid projects within this organization will be disabled if no action is taken within 30 days.
       {/if}
     </svelte:fragment>
     <svelte:fragment slot="buttons">

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { base } from '$app/paths';
  import { page } from '$app/state';
  import { Button } from '$lib/elements/forms';
  import { diffDays, toLocaleDate } from '$lib/helpers/date';
  import { HeaderAlert } from '$lib/layout';
  import { failedInvoice, hideBillingHeaderRoutes } from '$lib/stores/billing';
</script>

{#if $failedInvoice && !hideBillingHeaderRoutes.includes(page.url.pathname)}
  {@const daysPassed = diffDays(new Date($failedInvoice.dueAt), new Date())}
  <HeaderAlert title="Your projects are at risk">
    <svelte:fragment>
      {#if daysPassed > 30}
        Your scheduled payment on
        <b>{toLocaleDate($failedInvoice?.dueAt)}</b>
        failed. To resume write access of your organization, please update your billing details.
      {:else}
        Your scheduled payment on
        <b>{toLocaleDate($failedInvoice?.dueAt)}</b>
        failed. Access to paid projects within this organization will be disabled if no action is taken within 30 days.
      {/if}
    </svelte:fragment>
    <svelte:fragment slot="buttons">
      <Button href={`${base}/organization-${$failedInvoice?.teamId}/billing#paymentMethods`} secondary fullWidthMobile>
        <span class="text">Update billing details</span>
      </Button>
    </svelte:fragment>
  </HeaderAlert>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { base } from '$app/paths';
  import { page } from '$app/state';
  import { Button } from '$lib/elements/forms';
  import { diffDays, toLocaleDate } from '$lib/helpers/date';
  import { HeaderAlert } from '$lib/layout';
  import { failedInvoice, hideBillingHeaderRoutes } from '$lib/stores/billing';
</script>

{#if $failedInvoice && !hideBillingHeaderRoutes.includes(page.url.pathname)}
  {@const daysPassed = diffDays(new Date($failedInvoice.dueAt), new Date())}
  <HeaderAlert title="Your projects are at risk">
    <svelte:fragment>
      {#if daysPassed > 30}
        Your scheduled payment on <b>{toLocaleDate($failedInvoice?.dueAt)}</b>
        failed. To resume write access of your organization, please update your billing details.
      {:else}
        Your scheduled payment on <b>{toLocaleDate($failedInvoice?.dueAt)}</b>
        failed. Access to paid projects within this organization will be disabled if no action is taken within 30 days.
      {/if}
    </svelte:fragment>
    <svelte:fragment slot="buttons">
      <Button href={`${base}/organization-${$failedInvoice?.teamId}/billing#paymentMethods`} secondary fullWidthMobile>
        <span class="text">Update billing details</span>
      </Button>
    </svelte:fragment>
  </HeaderAlert>
{/if}

`````
