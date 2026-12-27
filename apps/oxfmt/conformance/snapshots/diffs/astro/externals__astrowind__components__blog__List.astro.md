# externals/astrowind/components/blog/List.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -9,8 +9,10 @@
 const { posts } = Astro.props
 ---
 
 <ul>
-  {posts.map((post) => <li class="mb-12 md:mb-20">
-    <Item {post} />
-  </li>)}
+  {posts.map((post) => (
+    <li class="mb-12 md:mb-20">
+      <Item {post} />
+    </li>
+  ))}
 </ul>

`````

### Actual (oxfmt)

`````astro
---
import Item from '~/components/blog/ListItem.astro'
import type { Post } from '~/types'

export interface Props {
  posts: Array<Post>
}

const { posts } = Astro.props
---

<ul>
  {posts.map((post) => (
    <li class="mb-12 md:mb-20">
      <Item {post} />
    </li>
  ))}
</ul>

`````

### Expected (prettier)

`````astro
---
import Item from '~/components/blog/ListItem.astro'
import type { Post } from '~/types'

export interface Props {
  posts: Array<Post>
}

const { posts } = Astro.props
---

<ul>
  {posts.map((post) => <li class="mb-12 md:mb-20">
    <Item {post} />
  </li>)}
</ul>

`````
