# externals/appwrite-console/progressbar/ProgressBar.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -89,10 +89,9 @@
     <Tooltip disabled={!item.tooltip} maxWidth="max-content">
       <div
         class="progressbar__content"
         style:background-color={item.color}
-        style:width={`${(item.size / maxSize) * 100}%`}>
-      </div>
+        style:width={`${(item.size / maxSize) * 100}%`}></div>
       <div slot="tooltip">
         <span class="u-bold">{item.tooltip.title}</span>
         {item.tooltip.label}
       </div>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import type { ProgressbarData, ProgressbarProps } from '$lib/components';
  import { Tooltip } from '@appwrite.io/pink-svelte';

  type $$Props = ProgressbarProps;

  /**
   * The max value of the progressbar
   */
  export let maxSize: $$Props['maxSize'];

  /**
   * Hides empty segments where size is <= 0;
   */
  export let hideEmptySegments: $$Props['hideEmptySegments'] = false;

  /**
   * The data for the progressbar
   */
  export let data: $$Props['data'];

  $: segments = hideEmptySegments ? data.filter((item) => item.size > 0) : data;

  /**
   * The remaining value of the progressbar
   */
  $: remainder = segments.reduce((sum: number, item: ProgressbarData) => sum - item.size, maxSize);

  $: segmentGap = segments.length > 1 ? '2px' : '0px';
</script>

<style lang="scss">
  :root {
    --progressbar-border-radius: 0.25rem;
    --progressbar-tooltip-label-color: #818186;
    --progressbar-tooltip-link-color: #6c6c71;
  }

  :global(.theme-dark) {
    --progressbar-background-color: var(--neutral-800, #2d2d31);
    --progressbar-tooltip-background-color: var(--neutral-800, #2d2d31);
    --progressbar-tooltip-border-color: var(--neutral-80, #424248);
  }
  :global(.theme-light) {
    --progressbar-background-color: var(--neutral-40, #f4f4f7);
    --progressbar-tooltip-background-color: #ffffff;
    --progressbar-tooltip-border-color: #ededf0;
  }

  .progressbar {
    &__container {
      height: 0.5rem;
      background-color: var(--progressbar-background-color);
      border-radius: var(--progressbar-border-radius);
      display: flex;
      flex-direction: row;
      gap: var(--progressbar-segment-gap, 2px);
      margin-top: 1rem;
      overflow: hidden;
    }

    &__content {
      height: 100%;
      min-width: 4px;
      display: flex;
      justify-content: center;

      &::before {
        content: '';
        height: 2.5rem;
        margin-top: -1.25rem;
        width: 100%;
      }

      &:first-child {
        border-top-left-radius: var(--progressbar-border-radius);
        border-bottom-left-radius: var(--progressbar-border-radius);
      }
      &:last-child {
        border-top-right-radius: var(--progressbar-border-radius);
        border-bottom-right-radius: var(--progressbar-border-radius);
      }
    }
  }
</style>

<section class="progressbar__container" style:--progressbar-segment-gap={segmentGap}>
  {#each segments as item}
    <Tooltip disabled={!item.tooltip} maxWidth="max-content">
      <div
        class="progressbar__content"
        style:background-color={item.color}
        style:width={`${(item.size / maxSize) * 100}%`}></div>
      <div slot="tooltip">
        <span class="u-bold">{item.tooltip.title}</span>
        {item.tooltip.label}
      </div>
    </Tooltip>
  {/each}
  {#if remainder > 0}
    <div class="progressbar__content" style:width={`${(remainder / maxSize) * 100}%`}></div>
  {/if}
</section>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import type { ProgressbarData, ProgressbarProps } from '$lib/components';
  import { Tooltip } from '@appwrite.io/pink-svelte';

  type $$Props = ProgressbarProps;

  /**
   * The max value of the progressbar
   */
  export let maxSize: $$Props['maxSize'];

  /**
   * Hides empty segments where size is <= 0;
   */
  export let hideEmptySegments: $$Props['hideEmptySegments'] = false;

  /**
   * The data for the progressbar
   */
  export let data: $$Props['data'];

  $: segments = hideEmptySegments ? data.filter((item) => item.size > 0) : data;

  /**
   * The remaining value of the progressbar
   */
  $: remainder = segments.reduce((sum: number, item: ProgressbarData) => sum - item.size, maxSize);

  $: segmentGap = segments.length > 1 ? '2px' : '0px';
</script>

<style lang="scss">
  :root {
    --progressbar-border-radius: 0.25rem;
    --progressbar-tooltip-label-color: #818186;
    --progressbar-tooltip-link-color: #6c6c71;
  }

  :global(.theme-dark) {
    --progressbar-background-color: var(--neutral-800, #2d2d31);
    --progressbar-tooltip-background-color: var(--neutral-800, #2d2d31);
    --progressbar-tooltip-border-color: var(--neutral-80, #424248);
  }
  :global(.theme-light) {
    --progressbar-background-color: var(--neutral-40, #f4f4f7);
    --progressbar-tooltip-background-color: #ffffff;
    --progressbar-tooltip-border-color: #ededf0;
  }

  .progressbar {
    &__container {
      height: 0.5rem;
      background-color: var(--progressbar-background-color);
      border-radius: var(--progressbar-border-radius);
      display: flex;
      flex-direction: row;
      gap: var(--progressbar-segment-gap, 2px);
      margin-top: 1rem;
      overflow: hidden;
    }

    &__content {
      height: 100%;
      min-width: 4px;
      display: flex;
      justify-content: center;

      &::before {
        content: '';
        height: 2.5rem;
        margin-top: -1.25rem;
        width: 100%;
      }

      &:first-child {
        border-top-left-radius: var(--progressbar-border-radius);
        border-bottom-left-radius: var(--progressbar-border-radius);
      }
      &:last-child {
        border-top-right-radius: var(--progressbar-border-radius);
        border-bottom-right-radius: var(--progressbar-border-radius);
      }
    }
  }
</style>

<section class="progressbar__container" style:--progressbar-segment-gap={segmentGap}>
  {#each segments as item}
    <Tooltip disabled={!item.tooltip} maxWidth="max-content">
      <div
        class="progressbar__content"
        style:background-color={item.color}
        style:width={`${(item.size / maxSize) * 100}%`}>
      </div>
      <div slot="tooltip">
        <span class="u-bold">{item.tooltip.title}</span>
        {item.tooltip.label}
      </div>
    </Tooltip>
  {/each}
  {#if remainder > 0}
    <div class="progressbar__content" style:width={`${(remainder / maxSize) * 100}%`}></div>
  {/if}
</section>

`````
