# externals/fulldev-ui/components/ui/banner/banner-container.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -27,14 +27,16 @@
   data-slot={dataSlot}
   {...props}
 >
   <slot />
-  {showClose && <button
-    type="button"
-    class="cn-banner-close absolute top-1/2 right-4 z-20 inline-flex shrink-0 -translate-y-1/2 items-center justify-center transition-colors outline-none disabled:pointer-events-none disabled:opacity-50 in-[[data-variant=floating]]:right-5"
-    aria-label={closeLabel}
-    data-slot="banner-close"
-  >
-    <XIcon class="size-4" />
-    <span class="sr-only">{closeLabel}</span>
-  </button>}
+  {showClose && (
+    <button
+      type="button"
+      class="cn-banner-close absolute top-1/2 right-4 z-20 inline-flex shrink-0 -translate-y-1/2 items-center justify-center transition-colors outline-none disabled:pointer-events-none disabled:opacity-50 in-[[data-variant=floating]]:right-5"
+      aria-label={closeLabel}
+      data-slot="banner-close"
+    >
+      <XIcon class="size-4" />
+      <span class="sr-only">{closeLabel}</span>
+    </button>
+  )}
 </div>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'
import XIcon from '@lucide/astro/icons/x'

import { cn } from '@/lib/utils'

type Props = HTMLAttributes<'div'> & {
  showClose?: boolean
  closeLabel?: string
}

const {
  class: className,
  showClose = true,
  closeLabel = 'Close',
  'data-slot': dataSlot = 'banner-container',
  ...props
} = Astro.props
---

<div
  class={cn(
    'relative mx-auto flex w-full max-w-[var(--container,var(--container-7xl))] gap-4 px-[var(--gutter,--spacing(4))]',
    showClose && 'pr-10',
    className,
  )}
  data-slot={dataSlot}
  {...props}
>
  <slot />
  {showClose && (
    <button
      type="button"
      class="cn-banner-close absolute top-1/2 right-4 z-20 inline-flex shrink-0 -translate-y-1/2 items-center justify-center transition-colors outline-none disabled:pointer-events-none disabled:opacity-50 in-[[data-variant=floating]]:right-5"
      aria-label={closeLabel}
      data-slot="banner-close"
    >
      <XIcon class="size-4" />
      <span class="sr-only">{closeLabel}</span>
    </button>
  )}
</div>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'
import XIcon from '@lucide/astro/icons/x'

import { cn } from '@/lib/utils'

type Props = HTMLAttributes<'div'> & {
  showClose?: boolean
  closeLabel?: string
}

const {
  class: className,
  showClose = true,
  closeLabel = 'Close',
  'data-slot': dataSlot = 'banner-container',
  ...props
} = Astro.props
---

<div
  class={cn(
    'relative mx-auto flex w-full max-w-[var(--container,var(--container-7xl))] gap-4 px-[var(--gutter,--spacing(4))]',
    showClose && 'pr-10',
    className,
  )}
  data-slot={dataSlot}
  {...props}
>
  <slot />
  {showClose && <button
    type="button"
    class="cn-banner-close absolute top-1/2 right-4 z-20 inline-flex shrink-0 -translate-y-1/2 items-center justify-center transition-colors outline-none disabled:pointer-events-none disabled:opacity-50 in-[[data-variant=floating]]:right-5"
    aria-label={closeLabel}
    data-slot="banner-close"
  >
    <XIcon class="size-4" />
    <span class="sr-only">{closeLabel}</span>
  </button>}
</div>

`````
