# externals/astro-examples/portfolio/src/pages/work.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -19,11 +19,13 @@
         tagline="See my most recent projects below to get an idea of my past experience."
         align="start"
       />
       <Grid variant="offset">
-        {projects.map((project) => <li>
-          <PortfolioPreview {project} />
-        </li>)}
+        {projects.map((project) => (
+          <li>
+            <PortfolioPreview {project} />
+          </li>
+        ))}
       </Grid>
     </main>
     <ContactCTA />
   </div>

`````

### Actual (oxfmt)

`````astro
---
import { getCollection } from 'astro:content'
import ContactCTA from '../components/ContactCTA.astro'
import Grid from '../components/Grid.astro'
import Hero from '../components/Hero.astro'
import PortfolioPreview from '../components/PortfolioPreview.astro'
import BaseLayout from '../layouts/BaseLayout.astro'

const projects = (await getCollection('work')).sort(
  (a, b) => b.data.publishDate.valueOf() - a.data.publishDate.valueOf(),
)
---

<BaseLayout title="My Work | Jeanine White" description="Learn about Jeanine White's most recent projects">
  <div class="stack gap-20">
    <main class="wrapper stack gap-8">
      <Hero
        title="My Work"
        tagline="See my most recent projects below to get an idea of my past experience."
        align="start"
      />
      <Grid variant="offset">
        {projects.map((project) => (
          <li>
            <PortfolioPreview {project} />
          </li>
        ))}
      </Grid>
    </main>
    <ContactCTA />
  </div>
</BaseLayout>

`````

### Expected (prettier)

`````astro
---
import { getCollection } from 'astro:content'
import ContactCTA from '../components/ContactCTA.astro'
import Grid from '../components/Grid.astro'
import Hero from '../components/Hero.astro'
import PortfolioPreview from '../components/PortfolioPreview.astro'
import BaseLayout from '../layouts/BaseLayout.astro'

const projects = (await getCollection('work')).sort(
  (a, b) => b.data.publishDate.valueOf() - a.data.publishDate.valueOf(),
)
---

<BaseLayout title="My Work | Jeanine White" description="Learn about Jeanine White's most recent projects">
  <div class="stack gap-20">
    <main class="wrapper stack gap-8">
      <Hero
        title="My Work"
        tagline="See my most recent projects below to get an idea of my past experience."
        align="start"
      />
      <Grid variant="offset">
        {projects.map((project) => <li>
          <PortfolioPreview {project} />
        </li>)}
      </Grid>
    </main>
    <ContactCTA />
  </div>
</BaseLayout>

`````
