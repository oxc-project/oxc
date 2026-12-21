# externals/astrowind/components/blog/Pagination.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -12,17 +12,23 @@
 
 const { prevUrl, nextUrl, prevText = 'Newer posts', nextText = 'Older posts' } = Astro.props
 ---
 
-{(prevUrl || nextUrl) && <div class="container flex">
-  <div class="flex flex-row mx-auto container justify-between">
-    <Button variant="tertiary" class={`md:px-3 px-3 mr-2 ${!prevUrl ? 'invisible' : ''}`} href={getPermalink(prevUrl)}>
-      <Icon name="tabler:chevron-left" class="w-6 h-6" />
-      <p class="ml-2">{prevText}</p>
-    </Button>
+{(prevUrl || nextUrl) && (
+  <div class="container flex">
+    <div class="flex flex-row mx-auto container justify-between">
+      <Button
+        variant="tertiary"
+        class={`md:px-3 px-3 mr-2 ${!prevUrl ? 'invisible' : ''}`}
+        href={getPermalink(prevUrl)}
+      >
+        <Icon name="tabler:chevron-left" class="w-6 h-6" />
+        <p class="ml-2">{prevText}</p>
+      </Button>
 
-    <Button variant="tertiary" class={`md:px-3 px-3 ${!nextUrl ? 'invisible' : ''}`} href={getPermalink(nextUrl)}>
-      <span class="mr-2">{nextText}</span>
-      <Icon name="tabler:chevron-right" class="w-6 h-6" />
-    </Button>
+      <Button variant="tertiary" class={`md:px-3 px-3 ${!nextUrl ? 'invisible' : ''}`} href={getPermalink(nextUrl)}>
+        <span class="mr-2">{nextText}</span>
+        <Icon name="tabler:chevron-right" class="w-6 h-6" />
+      </Button>
+    </div>
   </div>
-</div>}
+)}

`````

### Actual (oxfmt)

`````astro
---
import { Icon } from 'astro-icon/components'
import { getPermalink } from '~/utils/permalinks'
import Button from '~/components/ui/Button.astro'

export interface Props {
  prevUrl?: string
  nextUrl?: string
  prevText?: string
  nextText?: string
}

const { prevUrl, nextUrl, prevText = 'Newer posts', nextText = 'Older posts' } = Astro.props
---

{(prevUrl || nextUrl) && (
  <div class="container flex">
    <div class="flex flex-row mx-auto container justify-between">
      <Button
        variant="tertiary"
        class={`md:px-3 px-3 mr-2 ${!prevUrl ? 'invisible' : ''}`}
        href={getPermalink(prevUrl)}
      >
        <Icon name="tabler:chevron-left" class="w-6 h-6" />
        <p class="ml-2">{prevText}</p>
      </Button>

      <Button variant="tertiary" class={`md:px-3 px-3 ${!nextUrl ? 'invisible' : ''}`} href={getPermalink(nextUrl)}>
        <span class="mr-2">{nextText}</span>
        <Icon name="tabler:chevron-right" class="w-6 h-6" />
      </Button>
    </div>
  </div>
)}

`````

### Expected (prettier)

`````astro
---
import { Icon } from 'astro-icon/components'
import { getPermalink } from '~/utils/permalinks'
import Button from '~/components/ui/Button.astro'

export interface Props {
  prevUrl?: string
  nextUrl?: string
  prevText?: string
  nextText?: string
}

const { prevUrl, nextUrl, prevText = 'Newer posts', nextText = 'Older posts' } = Astro.props
---

{(prevUrl || nextUrl) && <div class="container flex">
  <div class="flex flex-row mx-auto container justify-between">
    <Button variant="tertiary" class={`md:px-3 px-3 mr-2 ${!prevUrl ? 'invisible' : ''}`} href={getPermalink(prevUrl)}>
      <Icon name="tabler:chevron-left" class="w-6 h-6" />
      <p class="ml-2">{prevText}</p>
    </Button>

    <Button variant="tertiary" class={`md:px-3 px-3 ${!nextUrl ? 'invisible' : ''}`} href={getPermalink(nextUrl)}>
      <span class="mr-2">{nextText}</span>
      <Icon name="tabler:chevron-right" class="w-6 h-6" />
    </Button>
  </div>
</div>}

`````
