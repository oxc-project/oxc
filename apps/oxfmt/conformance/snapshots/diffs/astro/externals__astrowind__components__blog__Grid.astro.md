# externals/astrowind/components/blog/Grid.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -9,8 +9,6 @@
 const { posts } = Astro.props
 ---
 
 <div class="grid gap-6 row-gap-5 md:grid-cols-2 lg:grid-cols-4 -mb-6">
-  {posts.map((post) => (
-    <Item {post} />
-  ))}
+  {posts.map((post) => <Item {post} />)}
 </div>

`````

### Actual (oxfmt)

`````astro
---
import Item from '~/components/blog/GridItem.astro'
import type { Post } from '~/types'

export interface Props {
  posts: Array<Post>
}

const { posts } = Astro.props
---

<div class="grid gap-6 row-gap-5 md:grid-cols-2 lg:grid-cols-4 -mb-6">
  {posts.map((post) => <Item {post} />)}
</div>

`````

### Expected (prettier)

`````astro
---
import Item from '~/components/blog/GridItem.astro'
import type { Post } from '~/types'

export interface Props {
  posts: Array<Post>
}

const { posts } = Astro.props
---

<div class="grid gap-6 row-gap-5 md:grid-cols-2 lg:grid-cols-4 -mb-6">
  {posts.map((post) => (
    <Item {post} />
  ))}
</div>

`````
