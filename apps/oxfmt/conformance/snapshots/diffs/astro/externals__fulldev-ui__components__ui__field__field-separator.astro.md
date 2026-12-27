# externals/fulldev-ui/components/ui/field/field-separator.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -16,11 +16,13 @@
   class={cn('cn-field-separator relative', className)}
   {...props}
 >
   <Separator class="absolute inset-0 top-1/2" />
-  {hasContent && <span
-    class="cn-field-separator-content bg-background relative mx-auto block w-fit"
-    data-slot="field-separator-content"
-  >
-    <slot />
-  </span>}
+  {hasContent && (
+    <span
+      class="cn-field-separator-content bg-background relative mx-auto block w-fit"
+      data-slot="field-separator-content"
+    >
+      <slot />
+    </span>
+  )}
 </div>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Separator } from '@/components/ui/separator'

type Props = HTMLAttributes<'div'>

const { class: className, ...props } = Astro.props
const hasContent = Astro.slots.has('default')
---

<div
  data-slot="field-separator"
  data-content={hasContent}
  class={cn('cn-field-separator relative', className)}
  {...props}
>
  <Separator class="absolute inset-0 top-1/2" />
  {hasContent && (
    <span
      class="cn-field-separator-content bg-background relative mx-auto block w-fit"
      data-slot="field-separator-content"
    >
      <slot />
    </span>
  )}
</div>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Separator } from '@/components/ui/separator'

type Props = HTMLAttributes<'div'>

const { class: className, ...props } = Astro.props
const hasContent = Astro.slots.has('default')
---

<div
  data-slot="field-separator"
  data-content={hasContent}
  class={cn('cn-field-separator relative', className)}
  {...props}
>
  <Separator class="absolute inset-0 top-1/2" />
  {hasContent && <span
    class="cn-field-separator-content bg-background relative mx-auto block w-fit"
    data-slot="field-separator-content"
  >
    <slot />
  </span>}
</div>

`````
