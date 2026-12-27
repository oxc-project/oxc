# externals/shadcn-svelte/drawer/drawer-content.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -24,9 +24,8 @@
     data-slot="drawer-content"
     class={cn('cn-drawer-content group/drawer-content fixed z-50', className)}
     {...restProps}>
     <div
-      class="cn-drawer-handle mx-auto hidden shrink-0 bg-muted group-data-[vaul-drawer-direction=bottom]/drawer-content:block">
-    </div>
+      class="cn-drawer-handle mx-auto hidden shrink-0 bg-muted group-data-[vaul-drawer-direction=bottom]/drawer-content:block"></div>
     {@render children?.()}
   </DrawerPrimitive.Content>
 </DrawerPortal>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Drawer as DrawerPrimitive } from 'vaul-svelte';
  import { cn } from '$lib/utils.js';
  import type { WithoutChildrenOrChild } from '$lib/utils.js';
  import DrawerOverlay from './drawer-overlay.svelte';
  import DrawerPortal from './drawer-portal.svelte';
  import type { ComponentProps } from 'svelte';

  let {
    ref = $bindable(null),
    class: className,
    portalProps,
    children,
    ...restProps
  }: DrawerPrimitive.ContentProps & {
    portalProps?: WithoutChildrenOrChild<ComponentProps<typeof DrawerPortal>>;
  } = $props();
</script>

<DrawerPortal {...portalProps}>
  <DrawerOverlay />
  <DrawerPrimitive.Content
    bind:ref
    data-slot="drawer-content"
    class={cn('cn-drawer-content group/drawer-content fixed z-50', className)}
    {...restProps}>
    <div
      class="cn-drawer-handle mx-auto hidden shrink-0 bg-muted group-data-[vaul-drawer-direction=bottom]/drawer-content:block"></div>
    {@render children?.()}
  </DrawerPrimitive.Content>
</DrawerPortal>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Drawer as DrawerPrimitive } from 'vaul-svelte';
  import { cn } from '$lib/utils.js';
  import type { WithoutChildrenOrChild } from '$lib/utils.js';
  import DrawerOverlay from './drawer-overlay.svelte';
  import DrawerPortal from './drawer-portal.svelte';
  import type { ComponentProps } from 'svelte';

  let {
    ref = $bindable(null),
    class: className,
    portalProps,
    children,
    ...restProps
  }: DrawerPrimitive.ContentProps & {
    portalProps?: WithoutChildrenOrChild<ComponentProps<typeof DrawerPortal>>;
  } = $props();
</script>

<DrawerPortal {...portalProps}>
  <DrawerOverlay />
  <DrawerPrimitive.Content
    bind:ref
    data-slot="drawer-content"
    class={cn('cn-drawer-content group/drawer-content fixed z-50', className)}
    {...restProps}>
    <div
      class="cn-drawer-handle mx-auto hidden shrink-0 bg-muted group-data-[vaul-drawer-direction=bottom]/drawer-content:block">
    </div>
    {@render children?.()}
  </DrawerPrimitive.Content>
</DrawerPortal>

`````
