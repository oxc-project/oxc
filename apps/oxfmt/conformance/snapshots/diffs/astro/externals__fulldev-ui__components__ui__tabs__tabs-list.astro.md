# externals/fulldev-ui/components/ui/tabs/tabs-list.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -12,12 +12,10 @@
 const { class: className, variant = 'default', ...props } = Astro.props
 ---
 
 <div data-slot="tabs-list" data-variant={variant} class={cn(tabsListVariants({ variant }), className)} {...props}>
-  {variant === 'line' && (
-    <div
-      data-slot="tabs-indicator"
-      class="bg-border/60 pointer-events-none absolute rounded-full transition-[left,top,width,height] duration-200 group-data-horizontal/tabs-list:bottom-0 group-data-horizontal/tabs-list:left-(--active-tab-left,0px) group-data-horizontal/tabs-list:h-0.5 group-data-horizontal/tabs-list:w-(--active-tab-width,0px) group-data-vertical/tabs-list:top-(--active-tab-top,0px) group-data-vertical/tabs-list:left-0 group-data-vertical/tabs-list:h-(--active-tab-height,0px) group-data-vertical/tabs-list:w-0.5"
-    />
-  )}
+  {variant === 'line' && <div
+    data-slot="tabs-indicator"
+    class="bg-border/60 pointer-events-none absolute rounded-full transition-[left,top,width,height] duration-200 group-data-horizontal/tabs-list:bottom-0 group-data-horizontal/tabs-list:left-(--active-tab-left,0px) group-data-horizontal/tabs-list:h-0.5 group-data-horizontal/tabs-list:w-(--active-tab-width,0px) group-data-vertical/tabs-list:top-(--active-tab-top,0px) group-data-vertical/tabs-list:left-0 group-data-vertical/tabs-list:h-(--active-tab-height,0px) group-data-vertical/tabs-list:w-0.5"
+  />}
   <slot />
 </div>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'

import { tabsListVariants } from './tabs-list-variants'

type Props = HTMLAttributes<'div'> & {
  variant?: 'default' | 'line'
}

const { class: className, variant = 'default', ...props } = Astro.props
---

<div data-slot="tabs-list" data-variant={variant} class={cn(tabsListVariants({ variant }), className)} {...props}>
  {variant === 'line' && <div
    data-slot="tabs-indicator"
    class="bg-border/60 pointer-events-none absolute rounded-full transition-[left,top,width,height] duration-200 group-data-horizontal/tabs-list:bottom-0 group-data-horizontal/tabs-list:left-(--active-tab-left,0px) group-data-horizontal/tabs-list:h-0.5 group-data-horizontal/tabs-list:w-(--active-tab-width,0px) group-data-vertical/tabs-list:top-(--active-tab-top,0px) group-data-vertical/tabs-list:left-0 group-data-vertical/tabs-list:h-(--active-tab-height,0px) group-data-vertical/tabs-list:w-0.5"
  />}
  <slot />
</div>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'

import { tabsListVariants } from './tabs-list-variants'

type Props = HTMLAttributes<'div'> & {
  variant?: 'default' | 'line'
}

const { class: className, variant = 'default', ...props } = Astro.props
---

<div data-slot="tabs-list" data-variant={variant} class={cn(tabsListVariants({ variant }), className)} {...props}>
  {variant === 'line' && (
    <div
      data-slot="tabs-indicator"
      class="bg-border/60 pointer-events-none absolute rounded-full transition-[left,top,width,height] duration-200 group-data-horizontal/tabs-list:bottom-0 group-data-horizontal/tabs-list:left-(--active-tab-left,0px) group-data-horizontal/tabs-list:h-0.5 group-data-horizontal/tabs-list:w-(--active-tab-width,0px) group-data-vertical/tabs-list:top-(--active-tab-top,0px) group-data-vertical/tabs-list:left-0 group-data-vertical/tabs-list:h-(--active-tab-height,0px) group-data-vertical/tabs-list:w-0.5"
    />
  )}
  <slot />
</div>

`````
