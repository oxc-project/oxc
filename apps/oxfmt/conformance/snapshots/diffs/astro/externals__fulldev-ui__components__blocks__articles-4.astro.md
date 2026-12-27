# externals/fulldev-ui/components/blocks/articles-4.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -39,40 +39,42 @@
 
     <div class="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
       {articles.map((article) => {
         const Wrapper = article.href != null ? 'a' : 'div'
-        return <Wrapper
-          href={article.href}
-          class={cn(
-            'flex h-full flex-col gap-4 rounded-xl border p-6',
-            article.href != null &&
-              'group hover:bg-muted/50 focus-visible:ring-ring/50 transition-colors focus-visible:ring-2 focus-visible:outline-none',
-          )}
-        >
-          <div class="flex flex-col gap-2">
-            <p class="text-muted-foreground text-sm font-medium">
-              {article.category}
-            </p>
-            <h3 class="text-foreground line-clamp-2 text-xl leading-snug font-semibold">
-              {article.title}
-            </h3>
-            <p class="text-muted-foreground line-clamp-2 text-sm leading-6">
-              {article.description}
-            </p>
-          </div>
-          <div class="mt-auto flex items-center gap-3">
-            <Avatar aria-hidden="true">
-              <AvatarImage src={article.author.image} />
-              <AvatarFallback>{article.author.initials}</AvatarFallback>
-            </Avatar>
-            <div class="flex flex-col">
-              <p class="text-sm font-medium">{article.author.name}</p>
-              <p class="text-muted-foreground text-xs">
-                {article.author.date}
+        return (
+          <Wrapper
+            href={article.href}
+            class={cn(
+              'flex h-full flex-col gap-4 rounded-xl border p-6',
+              article.href != null &&
+                'group hover:bg-muted/50 focus-visible:ring-ring/50 transition-colors focus-visible:ring-2 focus-visible:outline-none',
+            )}
+          >
+            <div class="flex flex-col gap-2">
+              <p class="text-muted-foreground text-sm font-medium">
+                {article.category}
               </p>
+              <h3 class="text-foreground line-clamp-2 text-xl leading-snug font-semibold">
+                {article.title}
+              </h3>
+              <p class="text-muted-foreground line-clamp-2 text-sm leading-6">
+                {article.description}
+              </p>
             </div>
-          </div>
-        </Wrapper>
+            <div class="mt-auto flex items-center gap-3">
+              <Avatar aria-hidden="true">
+                <AvatarImage src={article.author.image} />
+                <AvatarFallback>{article.author.initials}</AvatarFallback>
+              </Avatar>
+              <div class="flex flex-col">
+                <p class="text-sm font-medium">{article.author.name}</p>
+                <p class="text-muted-foreground text-xs">
+                  {article.author.date}
+                </p>
+              </div>
+            </div>
+          </Wrapper>
+        )
       })}
     </div>
   </SectionContainer>
 </Section>

`````

### Actual (oxfmt)

`````astro
---
import type { ImageMetadata } from 'astro'
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  articles: {
    category: string
    title: string
    description: string
    href?: string
    author: {
      image?: ImageMetadata
      initials: string
      name: string
      date: string
    }
  }[]
}

const { class: className, title, description, articles, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="mx-auto max-w-2xl text-center">
      <h2 class="text-3xl font-semibold tracking-tight text-balance sm:text-4xl">
        {title}
      </h2>
      <p class="text-muted-foreground mt-2 text-base leading-7 text-balance">
        {description}
      </p>
    </div>

    <div class="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
      {articles.map((article) => {
        const Wrapper = article.href != null ? 'a' : 'div'
        return (
          <Wrapper
            href={article.href}
            class={cn(
              'flex h-full flex-col gap-4 rounded-xl border p-6',
              article.href != null &&
                'group hover:bg-muted/50 focus-visible:ring-ring/50 transition-colors focus-visible:ring-2 focus-visible:outline-none',
            )}
          >
            <div class="flex flex-col gap-2">
              <p class="text-muted-foreground text-sm font-medium">
                {article.category}
              </p>
              <h3 class="text-foreground line-clamp-2 text-xl leading-snug font-semibold">
                {article.title}
              </h3>
              <p class="text-muted-foreground line-clamp-2 text-sm leading-6">
                {article.description}
              </p>
            </div>
            <div class="mt-auto flex items-center gap-3">
              <Avatar aria-hidden="true">
                <AvatarImage src={article.author.image} />
                <AvatarFallback>{article.author.initials}</AvatarFallback>
              </Avatar>
              <div class="flex flex-col">
                <p class="text-sm font-medium">{article.author.name}</p>
                <p class="text-muted-foreground text-xs">
                  {article.author.date}
                </p>
              </div>
            </div>
          </Wrapper>
        )
      })}
    </div>
  </SectionContainer>
</Section>

`````

### Expected (prettier)

`````astro
---
import type { ImageMetadata } from 'astro'
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  articles: {
    category: string
    title: string
    description: string
    href?: string
    author: {
      image?: ImageMetadata
      initials: string
      name: string
      date: string
    }
  }[]
}

const { class: className, title, description, articles, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="mx-auto max-w-2xl text-center">
      <h2 class="text-3xl font-semibold tracking-tight text-balance sm:text-4xl">
        {title}
      </h2>
      <p class="text-muted-foreground mt-2 text-base leading-7 text-balance">
        {description}
      </p>
    </div>

    <div class="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
      {articles.map((article) => {
        const Wrapper = article.href != null ? 'a' : 'div'
        return <Wrapper
          href={article.href}
          class={cn(
            'flex h-full flex-col gap-4 rounded-xl border p-6',
            article.href != null &&
              'group hover:bg-muted/50 focus-visible:ring-ring/50 transition-colors focus-visible:ring-2 focus-visible:outline-none',
          )}
        >
          <div class="flex flex-col gap-2">
            <p class="text-muted-foreground text-sm font-medium">
              {article.category}
            </p>
            <h3 class="text-foreground line-clamp-2 text-xl leading-snug font-semibold">
              {article.title}
            </h3>
            <p class="text-muted-foreground line-clamp-2 text-sm leading-6">
              {article.description}
            </p>
          </div>
          <div class="mt-auto flex items-center gap-3">
            <Avatar aria-hidden="true">
              <AvatarImage src={article.author.image} />
              <AvatarFallback>{article.author.initials}</AvatarFallback>
            </Avatar>
            <div class="flex flex-col">
              <p class="text-sm font-medium">{article.author.name}</p>
              <p class="text-muted-foreground text-xs">
                {article.author.date}
              </p>
            </div>
          </div>
        </Wrapper>
      })}
    </div>
  </SectionContainer>
</Section>

`````
