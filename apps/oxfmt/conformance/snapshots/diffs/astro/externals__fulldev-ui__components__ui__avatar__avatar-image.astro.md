# externals/fulldev-ui/components/ui/avatar/avatar-image.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -16,16 +16,14 @@
   ...props
 } = Astro.props
 ---
 
-{props.src && (
-  <Image
-    data-slot="avatar-image"
-    class={cn('cn-avatar-image absolute inset-0 z-10 aspect-square size-full object-cover', className)}
-    {alt}
-    {width}
-    {height}
-    {sizes}
-    {widths}
-    {...(props as any)}
-  />
-)}
+{props.src && <Image
+  data-slot="avatar-image"
+  class={cn('cn-avatar-image absolute inset-0 z-10 aspect-square size-full object-cover', className)}
+  {alt}
+  {width}
+  {height}
+  {sizes}
+  {widths}
+  {...(props as any)}
+/>}

`````

### Actual (oxfmt)

`````astro
---
import { Image } from 'astro:assets'
import type { ComponentProps } from 'astro/types'

import { cn } from '@/lib/utils'

type Props = Partial<ComponentProps<typeof Image>>

const {
  class: className,
  alt = '',
  width = 44,
  height = 44,
  sizes = '44px',
  widths = [44, 88, 176],
  ...props
} = Astro.props
---

{props.src && <Image
  data-slot="avatar-image"
  class={cn('cn-avatar-image absolute inset-0 z-10 aspect-square size-full object-cover', className)}
  {alt}
  {width}
  {height}
  {sizes}
  {widths}
  {...(props as any)}
/>}

`````

### Expected (prettier)

`````astro
---
import { Image } from 'astro:assets'
import type { ComponentProps } from 'astro/types'

import { cn } from '@/lib/utils'

type Props = Partial<ComponentProps<typeof Image>>

const {
  class: className,
  alt = '',
  width = 44,
  height = 44,
  sizes = '44px',
  widths = [44, 88, 176],
  ...props
} = Astro.props
---

{props.src && (
  <Image
    data-slot="avatar-image"
    class={cn('cn-avatar-image absolute inset-0 z-10 aspect-square size-full object-cover', className)}
    {alt}
    {width}
    {height}
    {sizes}
    {widths}
    {...(props as any)}
  />
)}

`````
