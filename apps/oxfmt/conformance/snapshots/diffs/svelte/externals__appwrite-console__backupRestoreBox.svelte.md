# externals/appwrite-console/backupRestoreBox.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -175,11 +175,9 @@
       {#if items.size > 0}
         <section class="upload-box">
           <header class="upload-box-header">
             <h4 class="upload-box-title">
-              <Typography.Text variant="m-500">
-                {titleText} ({items.size})
-              </Typography.Text>
+              <Typography.Text variant="m-500">{titleText} ({items.size})</Typography.Text>
             </h4>
             <button
               class="upload-box-button"
               class:is-open={openStates[key]}
@@ -210,10 +208,9 @@
                     </div>
                     <div
                       class="progress-bar-container"
                       class:is-danger={item.status === 'failed'}
-                      style="--graph-size:{graphSize(item.status)}%">
-                    </div>
+                      style="--graph-size:{graphSize(item.status)}%"></div>
                   </section>
                 </li>
               {/each}
             </ul>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { realtime } from '$lib/stores/sdk';
  import { type Payload } from '@appwrite.io/console';
  import { onMount } from 'svelte';
  import { isCloud, isSelfHosted } from '$lib/system';
  import { organization } from '$lib/stores/organization';
  import { Dependencies } from '$lib/constants';
  import { goto, invalidate } from '$app/navigation';
  import { page } from '$app/state';
  import { addNotification } from '$lib/stores/notifications';
  import { base } from '$app/paths';
  import { getProjectId } from '$lib/helpers/project';
  import { toLocaleDate } from '$lib/helpers/date';
  import { Typography } from '@appwrite.io/pink-svelte';
  import { type Models } from '@appwrite.io/console';

  const backupRestoreItems: {
    archives: Map<string, Models.BackupArchive>;
    restorations: Map<string, Models.BackupRestoration>;
  } = {
    archives: new Map(),
    restorations: new Map(),
  };

  const openStates = {
    archives: true,
    restorations: true,
  };

  $: showBackupRestoreBox = backupRestoreItems.archives.size > 0 || backupRestoreItems.restorations.size > 0;

  let lastDatabaseRestorationId = null;

  function showRestoreNotification(newDatabaseId: string, newDatabaseName: string) {
    if (newDatabaseId && newDatabaseName && lastDatabaseRestorationId !== newDatabaseId) {
      const region = page.params.region;
      const project = page.params.project;
      lastDatabaseRestorationId = newDatabaseId;

      addNotification({
        type: 'success',
        isHtml: true,
        message: `Restoration complete. <b>${newDatabaseName}</b> has been created.`,
        buttons: [
          {
            name: 'View restored data',
            method: () => {
              goto(`${base}/project-${region}-${project}/databases/database-${newDatabaseId}`);
            },
          },
        ],
      });
    }
  }

  function updateOrAddItem(payload: Payload) {
    // the internal structure still uses `$collection`,
    // and is basically an identifier of the op. type here!
    const { $id, status, $collection: type, policyId } = payload;
    if (type === 'archives' && policyId !== null) {
      return;
    }

    if (type in backupRestoreItems) {
      const collectionMap = backupRestoreItems[type];

      if (collectionMap.has($id)) {
        collectionMap.get($id).status = status;
        if (status === 'completed') {
          invalidate(Dependencies.BACKUPS);

          if (type === 'restorations') {
            const { newId, newName } = collectionMap.get($id).options?.['databases']?.['database'][0] || {};

            showRestoreNotification(newId, newName);
          }
        }
      } else if (status === 'pending' || status === 'processing' || status === 'uploading') {
        collectionMap.set($id, payload);
      }
      backupRestoreItems[type] = collectionMap;
    }
  }

  function graphSize(status: string): number {
    switch (status) {
      case 'pending':
        return 10;
      case 'processing':
        return 30;
      case 'uploading':
        return 60;
      case 'completed':
      case 'failed':
        return 100;
      default:
        return 0;
    }
  }

  function text(status: string, key: string) {
    const service = key === 'archives' ? 'backup' : 'restore';
    if (status === 'completed') {
      return `Database ${service} complete`;
    } else if (status === 'failed') {
      return `Database ${service} failed`;
    } else {
      return 'Preparing database...';
    }
  }

  function handleClose(which: string) {
    backupRestoreItems[which] = new Map();
    if (which === 'restorations') lastDatabaseRestorationId = null;
  }

  function backupName(item: Models.BackupArchive | Models.BackupRestoration, key: string) {
    const column = key === 'archives' ? '$createdAt' : 'startedAt';

    return toLocaleDate(item[column]);
  }

  onMount(() => {
    // fast path: don't subscribe if org doesn't support backups or is self-hosted.
    if (isSelfHosted || (isCloud && !$organization?.billingPlanDetails.backupsEnabled)) return;

    return realtime.forProject(page.params.region, 'console', (response) => {
      if (!response.channels.includes(`projects.${getProjectId()}`)) return;

      if (response.events.includes('archives.*') || response.events.includes('restorations.*')) {
        updateOrAddItem(response.payload);
      }
    });
  });
</script>

<style lang="scss">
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

  .progress-bar-container {
    height: 4px;

    &::before {
      height: 4px;
      background-color: var(--bgcolor-neutral-invert);
    }

    &.is-danger::before {
      height: 4px;
      background-color: var(--bgcolor-error);
    }
  }
</style>

{#if showBackupRestoreBox}
  <div class="box-holder u-flex u-flex-vertical u-gap-16" style="align-items: end">
    {#each Object.keys(backupRestoreItems) as key}
      {@const isBackup = key === 'archives'}
      {@const items = backupRestoreItems[key]}
      {@const titleText = isBackup ? 'Backup status' : 'Restoration status'}

      {#if items.size > 0}
        <section class="upload-box">
          <header class="upload-box-header">
            <h4 class="upload-box-title">
              <Typography.Text variant="m-500">{titleText} ({items.size})</Typography.Text>
            </h4>
            <button
              class="upload-box-button"
              class:is-open={openStates[key]}
              aria-label="toggle upload box"
              on:click={() => {
                openStates[key] = !openStates[key];
              }}>
              <span class="icon-cheveron-up" aria-hidden="true"></span>
            </button>
            <button class="upload-box-button" aria-label="close backup restore box" on:click={() => handleClose(key)}>
              <span class="icon-x" aria-hidden="true"></span>
            </button>
          </header>

          <div class="upload-box-content" class:is-open={openStates[key]}>
            <ul class="upload-box-list">
              {#each [...items.values()] as item (item.$id)}
                <li class="upload-box-item">
                  <section class="progress-bar u-width-full-line">
                    <div class="progress-bar-top-line u-flex u-gap-8 u-main-space-between">
                      <Typography.Text>
                        {text(item.status, key)}
                      </Typography.Text>

                      <Typography.Caption variant="400">
                        {backupName(item, key)}
                      </Typography.Caption>
                    </div>
                    <div
                      class="progress-bar-container"
                      class:is-danger={item.status === 'failed'}
                      style="--graph-size:{graphSize(item.status)}%"></div>
                  </section>
                </li>
              {/each}
            </ul>
          </div>
        </section>
      {/if}
    {/each}
  </div>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { realtime } from '$lib/stores/sdk';
  import { type Payload } from '@appwrite.io/console';
  import { onMount } from 'svelte';
  import { isCloud, isSelfHosted } from '$lib/system';
  import { organization } from '$lib/stores/organization';
  import { Dependencies } from '$lib/constants';
  import { goto, invalidate } from '$app/navigation';
  import { page } from '$app/state';
  import { addNotification } from '$lib/stores/notifications';
  import { base } from '$app/paths';
  import { getProjectId } from '$lib/helpers/project';
  import { toLocaleDate } from '$lib/helpers/date';
  import { Typography } from '@appwrite.io/pink-svelte';
  import { type Models } from '@appwrite.io/console';

  const backupRestoreItems: {
    archives: Map<string, Models.BackupArchive>;
    restorations: Map<string, Models.BackupRestoration>;
  } = {
    archives: new Map(),
    restorations: new Map(),
  };

  const openStates = {
    archives: true,
    restorations: true,
  };

  $: showBackupRestoreBox = backupRestoreItems.archives.size > 0 || backupRestoreItems.restorations.size > 0;

  let lastDatabaseRestorationId = null;

  function showRestoreNotification(newDatabaseId: string, newDatabaseName: string) {
    if (newDatabaseId && newDatabaseName && lastDatabaseRestorationId !== newDatabaseId) {
      const region = page.params.region;
      const project = page.params.project;
      lastDatabaseRestorationId = newDatabaseId;

      addNotification({
        type: 'success',
        isHtml: true,
        message: `Restoration complete. <b>${newDatabaseName}</b> has been created.`,
        buttons: [
          {
            name: 'View restored data',
            method: () => {
              goto(`${base}/project-${region}-${project}/databases/database-${newDatabaseId}`);
            },
          },
        ],
      });
    }
  }

  function updateOrAddItem(payload: Payload) {
    // the internal structure still uses `$collection`,
    // and is basically an identifier of the op. type here!
    const { $id, status, $collection: type, policyId } = payload;
    if (type === 'archives' && policyId !== null) {
      return;
    }

    if (type in backupRestoreItems) {
      const collectionMap = backupRestoreItems[type];

      if (collectionMap.has($id)) {
        collectionMap.get($id).status = status;
        if (status === 'completed') {
          invalidate(Dependencies.BACKUPS);

          if (type === 'restorations') {
            const { newId, newName } = collectionMap.get($id).options?.['databases']?.['database'][0] || {};

            showRestoreNotification(newId, newName);
          }
        }
      } else if (status === 'pending' || status === 'processing' || status === 'uploading') {
        collectionMap.set($id, payload);
      }
      backupRestoreItems[type] = collectionMap;
    }
  }

  function graphSize(status: string): number {
    switch (status) {
      case 'pending':
        return 10;
      case 'processing':
        return 30;
      case 'uploading':
        return 60;
      case 'completed':
      case 'failed':
        return 100;
      default:
        return 0;
    }
  }

  function text(status: string, key: string) {
    const service = key === 'archives' ? 'backup' : 'restore';
    if (status === 'completed') {
      return `Database ${service} complete`;
    } else if (status === 'failed') {
      return `Database ${service} failed`;
    } else {
      return 'Preparing database...';
    }
  }

  function handleClose(which: string) {
    backupRestoreItems[which] = new Map();
    if (which === 'restorations') lastDatabaseRestorationId = null;
  }

  function backupName(item: Models.BackupArchive | Models.BackupRestoration, key: string) {
    const column = key === 'archives' ? '$createdAt' : 'startedAt';

    return toLocaleDate(item[column]);
  }

  onMount(() => {
    // fast path: don't subscribe if org doesn't support backups or is self-hosted.
    if (isSelfHosted || (isCloud && !$organization?.billingPlanDetails.backupsEnabled)) return;

    return realtime.forProject(page.params.region, 'console', (response) => {
      if (!response.channels.includes(`projects.${getProjectId()}`)) return;

      if (response.events.includes('archives.*') || response.events.includes('restorations.*')) {
        updateOrAddItem(response.payload);
      }
    });
  });
</script>

<style lang="scss">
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

  .progress-bar-container {
    height: 4px;

    &::before {
      height: 4px;
      background-color: var(--bgcolor-neutral-invert);
    }

    &.is-danger::before {
      height: 4px;
      background-color: var(--bgcolor-error);
    }
  }
</style>

{#if showBackupRestoreBox}
  <div class="box-holder u-flex u-flex-vertical u-gap-16" style="align-items: end">
    {#each Object.keys(backupRestoreItems) as key}
      {@const isBackup = key === 'archives'}
      {@const items = backupRestoreItems[key]}
      {@const titleText = isBackup ? 'Backup status' : 'Restoration status'}

      {#if items.size > 0}
        <section class="upload-box">
          <header class="upload-box-header">
            <h4 class="upload-box-title">
              <Typography.Text variant="m-500">
                {titleText} ({items.size})
              </Typography.Text>
            </h4>
            <button
              class="upload-box-button"
              class:is-open={openStates[key]}
              aria-label="toggle upload box"
              on:click={() => {
                openStates[key] = !openStates[key];
              }}>
              <span class="icon-cheveron-up" aria-hidden="true"></span>
            </button>
            <button class="upload-box-button" aria-label="close backup restore box" on:click={() => handleClose(key)}>
              <span class="icon-x" aria-hidden="true"></span>
            </button>
          </header>

          <div class="upload-box-content" class:is-open={openStates[key]}>
            <ul class="upload-box-list">
              {#each [...items.values()] as item (item.$id)}
                <li class="upload-box-item">
                  <section class="progress-bar u-width-full-line">
                    <div class="progress-bar-top-line u-flex u-gap-8 u-main-space-between">
                      <Typography.Text>
                        {text(item.status, key)}
                      </Typography.Text>

                      <Typography.Caption variant="400">
                        {backupName(item, key)}
                      </Typography.Caption>
                    </div>
                    <div
                      class="progress-bar-container"
                      class:is-danger={item.status === 'failed'}
                      style="--graph-size:{graphSize(item.status)}%">
                    </div>
                  </section>
                </li>
              {/each}
            </ul>
          </div>
        </section>
      {/if}
    {/each}
  </div>
{/if}

`````
