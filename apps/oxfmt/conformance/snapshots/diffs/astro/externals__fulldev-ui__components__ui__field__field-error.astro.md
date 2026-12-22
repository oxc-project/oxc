# externals/fulldev-ui/components/ui/field/field-error.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -18,20 +18,19 @@
 const hasDefaultSlot = Astro.slots.has('default')
 const shouldRender = hasDefaultSlot || messages.length > 0
 ---
 
-{shouldRender && <div
-  role="alert"
-  data-slot="field-error"
-  class={cn('cn-field-error font-normal', className)}
-  {...props}
->
-  {hasDefaultSlot ? (
-    <slot />
-  ) : messages.length === 1 ? (
-    messages[0]
-  ) : (
-    <ul class="ml-4 flex list-disc flex-col gap-1">
-      {messages.map((message) => <li>{message}</li>)}
-    </ul>
-  )}
-</div>}
+{shouldRender && (
+  <div role="alert" data-slot="field-error" class={cn('cn-field-error font-normal', className)} {...props}>
+    {hasDefaultSlot ? (
+      <slot />
+    ) : messages.length === 1 ? (
+      messages[0]
+    ) : (
+      <ul class="ml-4 flex list-disc flex-col gap-1">
+        {messages.map((message) => (
+          <li>{message}</li>
+        ))}
+      </ul>
+    )}
+  </div>
+)}

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'

type Props = HTMLAttributes<'div'> & {
  errors?: Array<{ message?: string } | undefined>
}

const { class: className, errors, ...props } = Astro.props

const messages = [
  ...new Set(
    (errors ?? []).map((error) => error?.message?.trim()).filter((message): message is string => Boolean(message)),
  ),
]

const hasDefaultSlot = Astro.slots.has('default')
const shouldRender = hasDefaultSlot || messages.length > 0
---

{shouldRender && (
  <div role="alert" data-slot="field-error" class={cn('cn-field-error font-normal', className)} {...props}>
    {hasDefaultSlot ? (
      <slot />
    ) : messages.length === 1 ? (
      messages[0]
    ) : (
      <ul class="ml-4 flex list-disc flex-col gap-1">
        {messages.map((message) => (
          <li>{message}</li>
        ))}
      </ul>
    )}
  </div>
)}

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'

type Props = HTMLAttributes<'div'> & {
  errors?: Array<{ message?: string } | undefined>
}

const { class: className, errors, ...props } = Astro.props

const messages = [
  ...new Set(
    (errors ?? []).map((error) => error?.message?.trim()).filter((message): message is string => Boolean(message)),
  ),
]

const hasDefaultSlot = Astro.slots.has('default')
const shouldRender = hasDefaultSlot || messages.length > 0
---

{shouldRender && <div
  role="alert"
  data-slot="field-error"
  class={cn('cn-field-error font-normal', className)}
  {...props}
>
  {hasDefaultSlot ? (
    <slot />
  ) : messages.length === 1 ? (
    messages[0]
  ) : (
    <ul class="ml-4 flex list-disc flex-col gap-1">
      {messages.map((message) => <li>{message}</li>)}
    </ul>
  )}
</div>}

`````
