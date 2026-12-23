# externals/appwrite-console/logs/loggingAlert.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -11,15 +11,17 @@
   <Alert.Inline status="info" title="Your logs are disabled">
     To view logs and errors, enable them in your
     <Link href={`${base}/project-${page.params.region}-${page.params.project}/sites/site-${page.params.site}/settings`}>
       site settings
-    </Link>.
+    </Link>
+    .
   </Alert.Inline>
 {:else if product === 'function'}
   <Alert.Inline status="info" title="Your execution logs are disabled">
     To view execution logs and errors, enable them in your
     <Link
       href={`${base}/project-${page.params.region}-${page.params.project}/functions/function-${page.params.function}/settings`}>
       function settings
-    </Link>.
+    </Link>
+    .
   </Alert.Inline>
 {/if}

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { base } from '$app/paths';
  import { page } from '$app/state';
  import { Link } from '$lib/elements';
  import { Alert } from '@appwrite.io/pink-svelte';

  export let product: 'site' | 'function';
</script>

{#if product === 'site'}
  <Alert.Inline status="info" title="Your logs are disabled">
    To view logs and errors, enable them in your
    <Link href={`${base}/project-${page.params.region}-${page.params.project}/sites/site-${page.params.site}/settings`}>
      site settings
    </Link>
    .
  </Alert.Inline>
{:else if product === 'function'}
  <Alert.Inline status="info" title="Your execution logs are disabled">
    To view execution logs and errors, enable them in your
    <Link
      href={`${base}/project-${page.params.region}-${page.params.project}/functions/function-${page.params.function}/settings`}>
      function settings
    </Link>
    .
  </Alert.Inline>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { base } from '$app/paths';
  import { page } from '$app/state';
  import { Link } from '$lib/elements';
  import { Alert } from '@appwrite.io/pink-svelte';

  export let product: 'site' | 'function';
</script>

{#if product === 'site'}
  <Alert.Inline status="info" title="Your logs are disabled">
    To view logs and errors, enable them in your
    <Link href={`${base}/project-${page.params.region}-${page.params.project}/sites/site-${page.params.site}/settings`}>
      site settings
    </Link>.
  </Alert.Inline>
{:else if product === 'function'}
  <Alert.Inline status="info" title="Your execution logs are disabled">
    To view execution logs and errors, enable them in your
    <Link
      href={`${base}/project-${page.params.region}-${page.params.project}/functions/function-${page.params.function}/settings`}>
      function settings
    </Link>.
  </Alert.Inline>
{/if}

`````
