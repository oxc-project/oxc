# externals/appwrite-console/filters/quickFilters.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -45,9 +45,11 @@
       <Icon icon={IconFilterLine} size="s" />
     </Button>
   {/if}
   <svelte:fragment slot="menu">
-    {#each filterCols.filter((f) => f?.options) as filter (filter.title + filter.id)}
+    {#each
+      filterCols.filter((f) => f?.options) as filter (filter.title + filter.id)
+    }
       {#if filter.options}
         <QuickfiltersSubMenu
           {filter}
           variant={filter?.array ? "checkbox" : "radio"}

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import type { Column } from "$lib/helpers/types";
  import { type Writable } from "svelte/store";
  import { CustomFilters } from "$lib/components/filters";
  import { addFilterAndApply, type FilterData } from "./quickFilters";
  import { parsedTags } from "./setFilters";
  import Menu from "../menu/menu.svelte";
  import { Button } from "$lib/elements/forms";
  import { Icon } from "@appwrite.io/pink-svelte";
  import { IconFilterLine } from "@appwrite.io/pink-icons-svelte";
  import QuickfiltersSubMenu from "./quickfiltersSubMenu.svelte";

  let {
    columns,
    filterCols,
    analyticsSource,
    buttonVariant = "ghost",
  }: {
    columns: Writable<Column[]>;
    filterCols: FilterData[];
    analyticsSource?: string;
    buttonVariant?: "ghost" | "secondary";
  } = $props();
</script>

<Menu>
  {#if buttonVariant === "secondary"}
    <Button
      ariaLabel="Filters"
      secondary
      size="s"
      badge={$parsedTags?.length ? `${$parsedTags.length}` : undefined}
    >
      <Icon icon={IconFilterLine} size="s" slot="start" />
      <span class="text">Filters</span>
    </Button>
  {:else}
    <Button
      ariaLabel="Filters"
      text
      icon
      size="s"
      badge={$parsedTags?.length ? `${$parsedTags.length}` : undefined}
    >
      <Icon icon={IconFilterLine} size="s" />
    </Button>
  {/if}
  <svelte:fragment slot="menu">
    {#each
      filterCols.filter((f) => f?.options) as filter (filter.title + filter.id)
    }
      {#if filter.options}
        <QuickfiltersSubMenu
          {filter}
          variant={filter?.array ? "checkbox" : "radio"}
          on:add={(e) => {
            addFilterAndApply(
              filter.id,
              filter.title,
              filter.operator,
              e.detail.value,
              filter?.array
                ? (filter.options
                    .filter((opt) => opt.checked)
                    .map((opt) => opt.value) ?? [])
                : [],
              $columns,
              analyticsSource,
            );
          }}
          on:clear={() => {
            addFilterAndApply(
              filter.id,
              filter.title,
              filter.operator,
              null,
              [],
              $columns,
              analyticsSource,
            );
          }}
        />
      {/if}
    {/each}
  </svelte:fragment>

  <svelte:fragment slot="end">
    <CustomFilters {columns} />
  </svelte:fragment>
</Menu>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import type { Column } from "$lib/helpers/types";
  import { type Writable } from "svelte/store";
  import { CustomFilters } from "$lib/components/filters";
  import { addFilterAndApply, type FilterData } from "./quickFilters";
  import { parsedTags } from "./setFilters";
  import Menu from "../menu/menu.svelte";
  import { Button } from "$lib/elements/forms";
  import { Icon } from "@appwrite.io/pink-svelte";
  import { IconFilterLine } from "@appwrite.io/pink-icons-svelte";
  import QuickfiltersSubMenu from "./quickfiltersSubMenu.svelte";

  let {
    columns,
    filterCols,
    analyticsSource,
    buttonVariant = "ghost",
  }: {
    columns: Writable<Column[]>;
    filterCols: FilterData[];
    analyticsSource?: string;
    buttonVariant?: "ghost" | "secondary";
  } = $props();
</script>

<Menu>
  {#if buttonVariant === "secondary"}
    <Button
      ariaLabel="Filters"
      secondary
      size="s"
      badge={$parsedTags?.length ? `${$parsedTags.length}` : undefined}
    >
      <Icon icon={IconFilterLine} size="s" slot="start" />
      <span class="text">Filters</span>
    </Button>
  {:else}
    <Button
      ariaLabel="Filters"
      text
      icon
      size="s"
      badge={$parsedTags?.length ? `${$parsedTags.length}` : undefined}
    >
      <Icon icon={IconFilterLine} size="s" />
    </Button>
  {/if}
  <svelte:fragment slot="menu">
    {#each filterCols.filter((f) => f?.options) as filter (filter.title + filter.id)}
      {#if filter.options}
        <QuickfiltersSubMenu
          {filter}
          variant={filter?.array ? "checkbox" : "radio"}
          on:add={(e) => {
            addFilterAndApply(
              filter.id,
              filter.title,
              filter.operator,
              e.detail.value,
              filter?.array
                ? (filter.options
                    .filter((opt) => opt.checked)
                    .map((opt) => opt.value) ?? [])
                : [],
              $columns,
              analyticsSource,
            );
          }}
          on:clear={() => {
            addFilterAndApply(
              filter.id,
              filter.title,
              filter.operator,
              null,
              [],
              $columns,
              analyticsSource,
            );
          }}
        />
      {/if}
    {/each}
  </svelte:fragment>

  <svelte:fragment slot="end">
    <CustomFilters {columns} />
  </svelte:fragment>
</Menu>

`````
