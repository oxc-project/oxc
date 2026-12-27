# externals/shadcn-svelte/progress/progress.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -20,7 +20,6 @@
   {...restProps}>
   <div
     data-slot="progress-indicator"
     class="cn-progress-indicator size-full flex-1 transition-all"
-    style="transform: translateX(-{100 - (100 * (value ?? 0)) / (max ?? 1)}%)">
-  </div>
+    style="transform: translateX(-{100 - (100 * (value ?? 0)) / (max ?? 1)}%)"></div>
 </ProgressPrimitive.Root>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Progress as ProgressPrimitive } from 'bits-ui';
  import { cn, type WithoutChildrenOrChild } from '$lib/utils.js';

  let {
    ref = $bindable(null),
    class: className,
    max = 100,
    value,
    ...restProps
  }: WithoutChildrenOrChild<ProgressPrimitive.RootProps> = $props();
</script>

<ProgressPrimitive.Root
  bind:ref
  data-slot="progress"
  class={cn('cn-progress relative flex w-full items-center overflow-x-hidden', className)}
  {value}
  {max}
  {...restProps}>
  <div
    data-slot="progress-indicator"
    class="cn-progress-indicator size-full flex-1 transition-all"
    style="transform: translateX(-{100 - (100 * (value ?? 0)) / (max ?? 1)}%)"></div>
</ProgressPrimitive.Root>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Progress as ProgressPrimitive } from 'bits-ui';
  import { cn, type WithoutChildrenOrChild } from '$lib/utils.js';

  let {
    ref = $bindable(null),
    class: className,
    max = 100,
    value,
    ...restProps
  }: WithoutChildrenOrChild<ProgressPrimitive.RootProps> = $props();
</script>

<ProgressPrimitive.Root
  bind:ref
  data-slot="progress"
  class={cn('cn-progress relative flex w-full items-center overflow-x-hidden', className)}
  {value}
  {max}
  {...restProps}>
  <div
    data-slot="progress-indicator"
    class="cn-progress-indicator size-full flex-1 transition-all"
    style="transform: translateX(-{100 - (100 * (value ?? 0)) / (max ?? 1)}%)">
  </div>
</ProgressPrimitive.Root>

`````
