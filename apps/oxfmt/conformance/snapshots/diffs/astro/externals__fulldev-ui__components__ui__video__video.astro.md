# externals/fulldev-ui/components/ui/video/video.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -46,15 +46,13 @@
 const embedSrc = getEmbedSrc(src)
 const isShort = src?.includes('/shorts/')
 ---
 
-{embedSrc && (
-  <iframe
-    src={embedSrc}
-    {title}
-    {allow}
-    {allowfullscreen}
-    class={cn('cn-video w-full', isShort ? 'aspect-9/16 max-w-xs' : 'aspect-video', className)}
-    data-slot={dataSlot}
-    {...props}
-  />
-)}
+{embedSrc && <iframe
+  src={embedSrc}
+  {title}
+  {allow}
+  {allowfullscreen}
+  class={cn('cn-video w-full', isShort ? 'aspect-9/16 max-w-xs' : 'aspect-video', className)}
+  data-slot={dataSlot}
+  {...props}
+/>}

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'

type Props = Omit<HTMLAttributes<'iframe'>, 'src'> & {
  src?: string
}

const {
  class: className,
  src,
  title = 'Embedded video',
  allow = 'accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share',
  allowfullscreen = true,
  'data-slot': dataSlot = 'video',
  ...props
} = Astro.props

const getEmbedSrc = (value?: string) => {
  if (!value) return undefined

  try {
    const url = new URL(value)
    const host = url.hostname.replace(/^www\./, '')

    if (host === 'youtube.com' && url.pathname === '/watch') {
      const id = url.searchParams.get('v')
      return id ? `https://www.youtube-nocookie.com/embed/${id}` : undefined
    }

    if (host === 'youtube.com' && url.pathname.startsWith('/shorts/')) {
      const id = url.pathname.split('/')[2]
      return id ? `https://www.youtube-nocookie.com/embed/${id}` : undefined
    }

    if (host === 'youtu.be') {
      const id = url.pathname.slice(1)
      return id ? `https://www.youtube-nocookie.com/embed/${id}` : undefined
    }
  } catch {
    return undefined
  }
}

const embedSrc = getEmbedSrc(src)
const isShort = src?.includes('/shorts/')
---

{embedSrc && <iframe
  src={embedSrc}
  {title}
  {allow}
  {allowfullscreen}
  class={cn('cn-video w-full', isShort ? 'aspect-9/16 max-w-xs' : 'aspect-video', className)}
  data-slot={dataSlot}
  {...props}
/>}

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'

type Props = Omit<HTMLAttributes<'iframe'>, 'src'> & {
  src?: string
}

const {
  class: className,
  src,
  title = 'Embedded video',
  allow = 'accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share',
  allowfullscreen = true,
  'data-slot': dataSlot = 'video',
  ...props
} = Astro.props

const getEmbedSrc = (value?: string) => {
  if (!value) return undefined

  try {
    const url = new URL(value)
    const host = url.hostname.replace(/^www\./, '')

    if (host === 'youtube.com' && url.pathname === '/watch') {
      const id = url.searchParams.get('v')
      return id ? `https://www.youtube-nocookie.com/embed/${id}` : undefined
    }

    if (host === 'youtube.com' && url.pathname.startsWith('/shorts/')) {
      const id = url.pathname.split('/')[2]
      return id ? `https://www.youtube-nocookie.com/embed/${id}` : undefined
    }

    if (host === 'youtu.be') {
      const id = url.pathname.slice(1)
      return id ? `https://www.youtube-nocookie.com/embed/${id}` : undefined
    }
  } catch {
    return undefined
  }
}

const embedSrc = getEmbedSrc(src)
const isShort = src?.includes('/shorts/')
---

{embedSrc && (
  <iframe
    src={embedSrc}
    {title}
    {allow}
    {allowfullscreen}
    class={cn('cn-video w-full', isShort ? 'aspect-9/16 max-w-xs' : 'aspect-video', className)}
    data-slot={dataSlot}
    {...props}
  />
)}

`````
