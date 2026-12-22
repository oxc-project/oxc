# externals/fulldev-ui/components/ui/rating/rating.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -26,15 +26,16 @@
 >
   {Array.from({ length: 5 }).map((_, index) => {
     const fillPercentage = index < Math.floor(value) ? 100 : index === Math.floor(value) ? (value % 1) * 100 : 0
 
-    return <span aria-hidden="true" class="text-muted-foreground/25 relative inline-flex size-[1em]">
-      <Star class="size-[1em] fill-current" />
-      {fillPercentage > 0 && <span
-        class="text-primary absolute inset-0 overflow-hidden"
-        style={{ width: `${fillPercentage}%` }}
-      >
+    return (
+      <span aria-hidden="true" class="text-muted-foreground/25 relative inline-flex size-[1em]">
         <Star class="size-[1em] fill-current" />
-      </span>}
-    </span>
+        {fillPercentage > 0 && (
+          <span class="text-primary absolute inset-0 overflow-hidden" style={{ width: `${fillPercentage}%` }}>
+            <Star class="size-[1em] fill-current" />
+          </span>
+        )}
+      </span>
+    )
   })}
 </div>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'
import Star from '@lucide/astro/icons/star'

import { cn } from '@/lib/utils'

type Props = HTMLAttributes<'div'> & {
  value?: number
}

const {
  value = 5,
  class: className,
  'aria-label': ariaLabel = `Rated ${value} out of 5`,
  'data-slot': dataSlot = 'rating',
  ...props
} = Astro.props
---

<div
  role="img"
  aria-label={ariaLabel}
  class={cn('flex items-center gap-1 text-base', className)}
  data-slot={dataSlot}
  {...props}
>
  {Array.from({ length: 5 }).map((_, index) => {
    const fillPercentage = index < Math.floor(value) ? 100 : index === Math.floor(value) ? (value % 1) * 100 : 0

    return (
      <span aria-hidden="true" class="text-muted-foreground/25 relative inline-flex size-[1em]">
        <Star class="size-[1em] fill-current" />
        {fillPercentage > 0 && (
          <span class="text-primary absolute inset-0 overflow-hidden" style={{ width: `${fillPercentage}%` }}>
            <Star class="size-[1em] fill-current" />
          </span>
        )}
      </span>
    )
  })}
</div>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'
import Star from '@lucide/astro/icons/star'

import { cn } from '@/lib/utils'

type Props = HTMLAttributes<'div'> & {
  value?: number
}

const {
  value = 5,
  class: className,
  'aria-label': ariaLabel = `Rated ${value} out of 5`,
  'data-slot': dataSlot = 'rating',
  ...props
} = Astro.props
---

<div
  role="img"
  aria-label={ariaLabel}
  class={cn('flex items-center gap-1 text-base', className)}
  data-slot={dataSlot}
  {...props}
>
  {Array.from({ length: 5 }).map((_, index) => {
    const fillPercentage = index < Math.floor(value) ? 100 : index === Math.floor(value) ? (value % 1) * 100 : 0

    return <span aria-hidden="true" class="text-muted-foreground/25 relative inline-flex size-[1em]">
      <Star class="size-[1em] fill-current" />
      {fillPercentage > 0 && <span
        class="text-primary absolute inset-0 overflow-hidden"
        style={{ width: `${fillPercentage}%` }}
      >
        <Star class="size-[1em] fill-current" />
      </span>}
    </span>
  })}
</div>

`````
