# externals/astro-examples/starlog/src/pages/index.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -11,22 +11,24 @@
   <main>
     <h1 class="page_title">Changelog</h1>
     <hr />
     <ul class="posts" transition:name="post">
-      {posts.map((post) => <li class="post">
-        <div class="version_wrapper">
-          <div class="version_info">
-            <a href={`/releases/${post.id}`}>
-              <div class="version_number">{post.data.versionNumber}</div>
-              <FormattedDate class="date" date={post.data.date} />
-            </a>
+      {posts.map((post) => (
+        <li class="post">
+          <div class="version_wrapper">
+            <div class="version_info">
+              <a href={`/releases/${post.id}`}>
+                <div class="version_number">{post.data.versionNumber}</div>
+                <FormattedDate class="date" date={post.data.date} />
+              </a>
+            </div>
           </div>
-        </div>
-        <div class="content">
-          {render(post).then(({ Content }) => (
-            <Content />
-          ))}
-        </div>
-      </li>)}
+          <div class="content">
+            {render(post).then(({ Content }) => (
+              <Content />
+            ))}
+          </div>
+        </li>
+      ))}
     </ul>
   </main>
 </Layout>

`````

### Actual (oxfmt)

`````astro
---
import { getCollection, render } from 'astro:content'
import FormattedDate from '../components/FormattedDate.astro'
import Layout from '../layouts/IndexLayout.astro'

const posts = await getCollection('releases')
posts.sort((a, b) => +b.data.date - +a.data.date)
---

<Layout>
  <main>
    <h1 class="page_title">Changelog</h1>
    <hr />
    <ul class="posts" transition:name="post">
      {posts.map((post) => (
        <li class="post">
          <div class="version_wrapper">
            <div class="version_info">
              <a href={`/releases/${post.id}`}>
                <div class="version_number">{post.data.versionNumber}</div>
                <FormattedDate class="date" date={post.data.date} />
              </a>
            </div>
          </div>
          <div class="content">
            {render(post).then(({ Content }) => (
              <Content />
            ))}
          </div>
        </li>
      ))}
    </ul>
  </main>
</Layout>

`````

### Expected (prettier)

`````astro
---
import { getCollection, render } from 'astro:content'
import FormattedDate from '../components/FormattedDate.astro'
import Layout from '../layouts/IndexLayout.astro'

const posts = await getCollection('releases')
posts.sort((a, b) => +b.data.date - +a.data.date)
---

<Layout>
  <main>
    <h1 class="page_title">Changelog</h1>
    <hr />
    <ul class="posts" transition:name="post">
      {posts.map((post) => <li class="post">
        <div class="version_wrapper">
          <div class="version_info">
            <a href={`/releases/${post.id}`}>
              <div class="version_number">{post.data.versionNumber}</div>
              <FormattedDate class="date" date={post.data.date} />
            </a>
          </div>
        </div>
        <div class="content">
          {render(post).then(({ Content }) => (
            <Content />
          ))}
        </div>
      </li>)}
    </ul>
  </main>
</Layout>

`````
