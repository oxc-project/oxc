# externals/appwrite-console/migrationBox.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -69,10 +69,9 @@
         </div>
         <div
           class="progress-bar-container"
           class:is-danger={migration.status === 'failed'}
-          style="--graph-size:{percentage}%">
-        </div>
+          style="--graph-size:{percentage}%"></div>
       </section>
     </div>
   </section>
 {/if}

`````

### Actual (oxfmt)

`````svelte
<script lang="ts" context="module">
  import { page } from '$app/state';
  import { parseIfString } from '$lib/helpers/object';
  import { getProjectId } from '$lib/helpers/project';
  import { realtime } from '$lib/stores/sdk';
  import type { Models } from '@appwrite.io/console';
  import { onMount } from 'svelte';
  import { calculatePercentage, type Counter } from '$lib/helpers/migration';
  import { writable } from 'svelte/store';

  export const showMigrationBox = writable(false);
</script>

<script lang="ts">
  let migration: Models.Migration;

  $: percentage = (function getPercentage() {
    if (!migration) return 0;
    if (migration.status === 'failed') return 100;
    if (migration.status === 'completed') return 100;

    const statusCounters = parseIfString(migration.statusCounters) as Record<string, Counter>;
    return calculatePercentage(statusCounters);
  })();

  onMount(() => {
    return realtime.forProject(page.params.region, ['console'], async (response) => {
      if (!response.channels.includes(`projects.${getProjectId()}`)) return;
      if (response.events.includes('migrations.*')) {
        const payload = response.payload as Models.Migration;
        if (payload.source === 'Backup') return;
        migration = payload;
      }
    });
  });
</script>

<style>
  .upload-box-title {
    font-size: 11px;
  }

  .upload-box-content {
    min-width: 400px;
    max-width: 100vw;
  }

  .upload-box-button {
    display: flex;
    align-items: center;
    justify-content: center;
  }
</style>

{#if $showMigrationBox && migration}
  <section class="upload-box">
    <header class="upload-box-header">
      <h4 class="upload-box-title">
        <span class="text">Importing Data</span>
      </h4>
      <button class="upload-box-button" aria-label="close migration box" on:click={() => ($showMigrationBox = false)}>
        <span class="icon-x" aria-hidden="true"></span>
      </button>
    </header>
    <div class="upload-box-content is-open">
      <section class="progress-bar u-padding-inline-16 u-padding-block-16">
        <div class="progress-bar-top-line u-flex u-gap-8 u-main-space-between">
          <span>{percentage}%</span>
        </div>
        <div
          class="progress-bar-container"
          class:is-danger={migration.status === 'failed'}
          style="--graph-size:{percentage}%"></div>
      </section>
    </div>
  </section>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts" context="module">
  import { page } from '$app/state';
  import { parseIfString } from '$lib/helpers/object';
  import { getProjectId } from '$lib/helpers/project';
  import { realtime } from '$lib/stores/sdk';
  import type { Models } from '@appwrite.io/console';
  import { onMount } from 'svelte';
  import { calculatePercentage, type Counter } from '$lib/helpers/migration';
  import { writable } from 'svelte/store';

  export const showMigrationBox = writable(false);
</script>

<script lang="ts">
  let migration: Models.Migration;

  $: percentage = (function getPercentage() {
    if (!migration) return 0;
    if (migration.status === 'failed') return 100;
    if (migration.status === 'completed') return 100;

    const statusCounters = parseIfString(migration.statusCounters) as Record<string, Counter>;
    return calculatePercentage(statusCounters);
  })();

  onMount(() => {
    return realtime.forProject(page.params.region, ['console'], async (response) => {
      if (!response.channels.includes(`projects.${getProjectId()}`)) return;
      if (response.events.includes('migrations.*')) {
        const payload = response.payload as Models.Migration;
        if (payload.source === 'Backup') return;
        migration = payload;
      }
    });
  });
</script>

<style>
  .upload-box-title {
    font-size: 11px;
  }

  .upload-box-content {
    min-width: 400px;
    max-width: 100vw;
  }

  .upload-box-button {
    display: flex;
    align-items: center;
    justify-content: center;
  }
</style>

{#if $showMigrationBox && migration}
  <section class="upload-box">
    <header class="upload-box-header">
      <h4 class="upload-box-title">
        <span class="text">Importing Data</span>
      </h4>
      <button class="upload-box-button" aria-label="close migration box" on:click={() => ($showMigrationBox = false)}>
        <span class="icon-x" aria-hidden="true"></span>
      </button>
    </header>
    <div class="upload-box-content is-open">
      <section class="progress-bar u-padding-inline-16 u-padding-block-16">
        <div class="progress-bar-top-line u-flex u-gap-8 u-main-space-between">
          <span>{percentage}%</span>
        </div>
        <div
          class="progress-bar-container"
          class:is-danger={migration.status === 'failed'}
          style="--graph-size:{percentage}%">
        </div>
      </section>
    </div>
  </section>
{/if}

`````
