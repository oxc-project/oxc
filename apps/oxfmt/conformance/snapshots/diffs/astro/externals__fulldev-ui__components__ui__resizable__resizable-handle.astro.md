# externals/fulldev-ui/components/ui/resizable/resizable-handle.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -20,12 +20,10 @@
     className,
   )}
   {...props}
 >
-  {withHandle && (
-    <div
-      data-slot="resizable-handle-indicator"
-      aria-hidden="true"
-      class="cn-resizable-handle-icon z-10 flex shrink-0"
-    />
-  )}
+  {withHandle && <div
+    data-slot="resizable-handle-indicator"
+    aria-hidden="true"
+    class="cn-resizable-handle-icon z-10 flex shrink-0"
+  />}
 </div>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'

type Props = HTMLAttributes<'div'> & {
  withHandle?: boolean
  disabled?: boolean
}

const { class: className, withHandle, disabled, ...props } = Astro.props
---

<div
  role="separator"
  data-slot="resizable-handle"
  data-disabled={disabled ? 'true' : undefined}
  class={cn(
    'bg-border ring-offset-background focus-visible:ring-ring data-active:bg-ring relative flex w-px shrink-0 items-center justify-center after:absolute after:inset-y-0 after:left-1/2 after:w-1 after:-translate-x-1/2 focus-visible:ring-1 focus-visible:outline-hidden aria-[orientation=horizontal]:h-px aria-[orientation=horizontal]:w-full aria-[orientation=horizontal]:after:inset-x-0 aria-[orientation=horizontal]:after:top-1/2 aria-[orientation=horizontal]:after:h-1 aria-[orientation=horizontal]:after:w-full aria-[orientation=horizontal]:after:translate-x-0 aria-[orientation=horizontal]:after:-translate-y-1/2 data-[disabled=true]:pointer-events-none data-[disabled=true]:opacity-50 [&[aria-orientation=horizontal]>div]:rotate-90',
    className,
  )}
  {...props}
>
  {withHandle && <div
    data-slot="resizable-handle-indicator"
    aria-hidden="true"
    class="cn-resizable-handle-icon z-10 flex shrink-0"
  />}
</div>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'

type Props = HTMLAttributes<'div'> & {
  withHandle?: boolean
  disabled?: boolean
}

const { class: className, withHandle, disabled, ...props } = Astro.props
---

<div
  role="separator"
  data-slot="resizable-handle"
  data-disabled={disabled ? 'true' : undefined}
  class={cn(
    'bg-border ring-offset-background focus-visible:ring-ring data-active:bg-ring relative flex w-px shrink-0 items-center justify-center after:absolute after:inset-y-0 after:left-1/2 after:w-1 after:-translate-x-1/2 focus-visible:ring-1 focus-visible:outline-hidden aria-[orientation=horizontal]:h-px aria-[orientation=horizontal]:w-full aria-[orientation=horizontal]:after:inset-x-0 aria-[orientation=horizontal]:after:top-1/2 aria-[orientation=horizontal]:after:h-1 aria-[orientation=horizontal]:after:w-full aria-[orientation=horizontal]:after:translate-x-0 aria-[orientation=horizontal]:after:-translate-y-1/2 data-[disabled=true]:pointer-events-none data-[disabled=true]:opacity-50 [&[aria-orientation=horizontal]>div]:rotate-90',
    className,
  )}
  {...props}
>
  {withHandle && (
    <div
      data-slot="resizable-handle-indicator"
      aria-hidden="true"
      class="cn-resizable-handle-icon z-10 flex shrink-0"
    />
  )}
</div>

`````
