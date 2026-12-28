# externals/appwrite-console/paginator.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -40,11 +40,9 @@
     <Layout.Stack direction="row" justifyContent="space-between" alignItems="center" wrap="wrap">
       {#if hasLimit}
         <Limit bind:limit sum={total} {name} />
       {:else}
-        <Typography.Text variant="m-400" color="--fgcolor-neutral-secondary">
-          Total results: {total}
-        </Typography.Text>
+        <Typography.Text variant="m-400" color="--fgcolor-neutral-secondary">Total results: {total}</Typography.Text>
       {/if}
 
       <PaginationInline {limit} bind:offset {total} {hidePages} />
     </Layout.Stack>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts" generics="T">
  import { Layout, Typography } from '@appwrite.io/pink-svelte';
  import PaginationInline from './paginationInline.svelte';
  import Limit from './limit.svelte';
  import type { Snippet } from 'svelte';

  let {
    items = [],
    limit = $bindable(5),
    hideFooter = false,
    hidePages = true,
    hasLimit = false,
    name = 'items',
    gap = 's',
    offset = $bindable(0),
    children,
    ...restProps
  }: {
    items: T[];
    limit?: number;
    hideFooter?: boolean;
    hidePages?: boolean;
    hasLimit?: boolean;
    name?: string;
    gap?: ('none' | 'xxxs' | 'xxs' | 'xs' | 's' | 'm' | 'l' | 'xl' | 'xxl' | 'xxxl') | undefined;
    offset?: number;
    children: Snippet<[T[], number]>;
    [key: string]: unknown;
  } = $props();

  let total = $derived(items.length);

  let paginatedItems = $derived(items.slice(offset, offset + limit));
</script>

<Layout.Stack {gap} {...restProps}>
  {@render children(paginatedItems, limit)}

  {#if !hideFooter}
    <Layout.Stack direction="row" justifyContent="space-between" alignItems="center" wrap="wrap">
      {#if hasLimit}
        <Limit bind:limit sum={total} {name} />
      {:else}
        <Typography.Text variant="m-400" color="--fgcolor-neutral-secondary">Total results: {total}</Typography.Text>
      {/if}

      <PaginationInline {limit} bind:offset {total} {hidePages} />
    </Layout.Stack>
  {/if}
</Layout.Stack>

`````

### Expected (prettier)

`````svelte
<script lang="ts" generics="T">
  import { Layout, Typography } from '@appwrite.io/pink-svelte';
  import PaginationInline from './paginationInline.svelte';
  import Limit from './limit.svelte';
  import type { Snippet } from 'svelte';

  let {
    items = [],
    limit = $bindable(5),
    hideFooter = false,
    hidePages = true,
    hasLimit = false,
    name = 'items',
    gap = 's',
    offset = $bindable(0),
    children,
    ...restProps
  }: {
    items: T[];
    limit?: number;
    hideFooter?: boolean;
    hidePages?: boolean;
    hasLimit?: boolean;
    name?: string;
    gap?: ('none' | 'xxxs' | 'xxs' | 'xs' | 's' | 'm' | 'l' | 'xl' | 'xxl' | 'xxxl') | undefined;
    offset?: number;
    children: Snippet<[T[], number]>;
    [key: string]: unknown;
  } = $props();

  let total = $derived(items.length);

  let paginatedItems = $derived(items.slice(offset, offset + limit));
</script>

<Layout.Stack {gap} {...restProps}>
  {@render children(paginatedItems, limit)}

  {#if !hideFooter}
    <Layout.Stack direction="row" justifyContent="space-between" alignItems="center" wrap="wrap">
      {#if hasLimit}
        <Limit bind:limit sum={total} {name} />
      {:else}
        <Typography.Text variant="m-400" color="--fgcolor-neutral-secondary">
          Total results: {total}
        </Typography.Text>
      {/if}

      <PaginationInline {limit} bind:offset {total} {hidePages} />
    </Layout.Stack>
  {/if}
</Layout.Stack>

`````
