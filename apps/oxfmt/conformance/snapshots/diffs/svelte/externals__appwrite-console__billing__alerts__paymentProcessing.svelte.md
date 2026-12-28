# externals/appwrite-console/billing/alerts/paymentProcessing.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -7,10 +7,15 @@
   } from "$lib/stores/billing";
   import { organization } from "$lib/stores/organization";
 </script>
 
-{#if $organization?.$id && $organization?.status === teamStatusUpgrading && !hideBillingHeaderRoutes.includes(page.url.pathname)}
+{#if
+  $organization?.$id &&
+  $organization?.status === teamStatusUpgrading &&
+  !hideBillingHeaderRoutes.includes(page.url.pathname)
+}
   <HeaderAlert title="Payment is processing" type="info">
-    Your plan will activate within a few minutes. You can keep using {$organization.name}
+    Your plan will activate within a few minutes. You can keep using
+    {$organization.name}
     while we confirm the charge with your bank.
   </HeaderAlert>
 {/if}

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { page } from "$app/state";
  import { HeaderAlert } from "$lib/layout";
  import {
    hideBillingHeaderRoutes,
    teamStatusUpgrading,
  } from "$lib/stores/billing";
  import { organization } from "$lib/stores/organization";
</script>

{#if
  $organization?.$id &&
  $organization?.status === teamStatusUpgrading &&
  !hideBillingHeaderRoutes.includes(page.url.pathname)
}
  <HeaderAlert title="Payment is processing" type="info">
    Your plan will activate within a few minutes. You can keep using
    {$organization.name}
    while we confirm the charge with your bank.
  </HeaderAlert>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { page } from "$app/state";
  import { HeaderAlert } from "$lib/layout";
  import {
    hideBillingHeaderRoutes,
    teamStatusUpgrading,
  } from "$lib/stores/billing";
  import { organization } from "$lib/stores/organization";
</script>

{#if $organization?.$id && $organization?.status === teamStatusUpgrading && !hideBillingHeaderRoutes.includes(page.url.pathname)}
  <HeaderAlert title="Payment is processing" type="info">
    Your plan will activate within a few minutes. You can keep using {$organization.name}
    while we confirm the charge with your bank.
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
@@ -4,10 +4,14 @@
   import { hideBillingHeaderRoutes, teamStatusUpgrading } from '$lib/stores/billing';
   import { organization } from '$lib/stores/organization';
 </script>
 
-{#if $organization?.$id && $organization?.status === teamStatusUpgrading && !hideBillingHeaderRoutes.includes(page.url.pathname)}
+{#if
+  $organization?.$id &&
+  $organization?.status === teamStatusUpgrading &&
+  !hideBillingHeaderRoutes.includes(page.url.pathname)
+}
   <HeaderAlert title="Payment is processing" type="info">
-    Your plan will activate within a few minutes. You can keep using {$organization.name} while we confirm the charge with
-    your bank.
+    Your plan will activate within a few minutes. You can keep using {$organization.name} while we confirm the charge
+    with your bank.
   </HeaderAlert>
 {/if}

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { page } from '$app/state';
  import { HeaderAlert } from '$lib/layout';
  import { hideBillingHeaderRoutes, teamStatusUpgrading } from '$lib/stores/billing';
  import { organization } from '$lib/stores/organization';
</script>

{#if
  $organization?.$id &&
  $organization?.status === teamStatusUpgrading &&
  !hideBillingHeaderRoutes.includes(page.url.pathname)
}
  <HeaderAlert title="Payment is processing" type="info">
    Your plan will activate within a few minutes. You can keep using {$organization.name} while we confirm the charge
    with your bank.
  </HeaderAlert>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { page } from '$app/state';
  import { HeaderAlert } from '$lib/layout';
  import { hideBillingHeaderRoutes, teamStatusUpgrading } from '$lib/stores/billing';
  import { organization } from '$lib/stores/organization';
</script>

{#if $organization?.$id && $organization?.status === teamStatusUpgrading && !hideBillingHeaderRoutes.includes(page.url.pathname)}
  <HeaderAlert title="Payment is processing" type="info">
    Your plan will activate within a few minutes. You can keep using {$organization.name} while we confirm the charge with
    your bank.
  </HeaderAlert>
{/if}

`````
