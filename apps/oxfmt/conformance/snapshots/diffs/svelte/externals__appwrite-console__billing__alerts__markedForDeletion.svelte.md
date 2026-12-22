# externals/appwrite-console/billing/alerts/markedForDeletion.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -4,12 +4,16 @@
   import { hideBillingHeaderRoutes } from "$lib/stores/billing";
   import { organization } from "$lib/stores/organization";
 </script>
 
-{#if $organization?.markedForDeletion && !hideBillingHeaderRoutes.includes(page.url.pathname)}
+{#if
+  $organization?.markedForDeletion &&
+  !hideBillingHeaderRoutes.includes(page.url.pathname)
+}
   <HeaderAlert title="Organization flagged for deletion">
     <svelte:fragment>
-      All existing projects in the {$organization.name} organization have been paused.
-      This organization will be deleted once your upcoming invoice is processed successfully.
+      All existing projects in the {$organization.name} organization have been
+      paused. This organization will be deleted once your upcoming invoice is
+      processed successfully.
     </svelte:fragment>
   </HeaderAlert>
 {/if}

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { page } from "$app/state";
  import { HeaderAlert } from "$lib/layout";
  import { hideBillingHeaderRoutes } from "$lib/stores/billing";
  import { organization } from "$lib/stores/organization";
</script>

{#if
  $organization?.markedForDeletion &&
  !hideBillingHeaderRoutes.includes(page.url.pathname)
}
  <HeaderAlert title="Organization flagged for deletion">
    <svelte:fragment>
      All existing projects in the {$organization.name} organization have been
      paused. This organization will be deleted once your upcoming invoice is
      processed successfully.
    </svelte:fragment>
  </HeaderAlert>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { page } from "$app/state";
  import { HeaderAlert } from "$lib/layout";
  import { hideBillingHeaderRoutes } from "$lib/stores/billing";
  import { organization } from "$lib/stores/organization";
</script>

{#if $organization?.markedForDeletion && !hideBillingHeaderRoutes.includes(page.url.pathname)}
  <HeaderAlert title="Organization flagged for deletion">
    <svelte:fragment>
      All existing projects in the {$organization.name} organization have been paused.
      This organization will be deleted once your upcoming invoice is processed successfully.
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
@@ -7,9 +7,9 @@
 
 {#if $organization?.markedForDeletion && !hideBillingHeaderRoutes.includes(page.url.pathname)}
   <HeaderAlert title="Organization flagged for deletion">
     <svelte:fragment>
-      All existing projects in the {$organization.name} organization have been paused. This organization will be deleted once
-      your upcoming invoice is processed successfully.
+      All existing projects in the {$organization.name} organization have been paused. This organization will be deleted
+      once your upcoming invoice is processed successfully.
     </svelte:fragment>
   </HeaderAlert>
 {/if}

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { page } from '$app/state';
  import { HeaderAlert } from '$lib/layout';
  import { hideBillingHeaderRoutes } from '$lib/stores/billing';
  import { organization } from '$lib/stores/organization';
</script>

{#if $organization?.markedForDeletion && !hideBillingHeaderRoutes.includes(page.url.pathname)}
  <HeaderAlert title="Organization flagged for deletion">
    <svelte:fragment>
      All existing projects in the {$organization.name} organization have been paused. This organization will be deleted
      once your upcoming invoice is processed successfully.
    </svelte:fragment>
  </HeaderAlert>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { page } from '$app/state';
  import { HeaderAlert } from '$lib/layout';
  import { hideBillingHeaderRoutes } from '$lib/stores/billing';
  import { organization } from '$lib/stores/organization';
</script>

{#if $organization?.markedForDeletion && !hideBillingHeaderRoutes.includes(page.url.pathname)}
  <HeaderAlert title="Organization flagged for deletion">
    <svelte:fragment>
      All existing projects in the {$organization.name} organization have been paused. This organization will be deleted once
      your upcoming invoice is processed successfully.
    </svelte:fragment>
  </HeaderAlert>
{/if}

`````
