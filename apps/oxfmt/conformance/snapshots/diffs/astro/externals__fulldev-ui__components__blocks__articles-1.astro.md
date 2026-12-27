# externals/fulldev-ui/components/blocks/articles-1.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -40,47 +40,49 @@
 
     <div class="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
       {articles.map((article) => {
         const Wrapper = article.href != null ? 'a' : 'div'
-        return <Wrapper
-          href={article.href}
-          class={cn(
-            'flex h-full flex-col gap-4 rounded-xl p-4',
-            article.href != null &&
-              'group hover:bg-muted/50 focus-visible:ring-ring/50 transition-colors focus-visible:ring-2 focus-visible:outline-none',
-          )}
-        >
-          <Image
-            src={article.image.src}
-            alt={article.image.alt}
-            class="-mx-4 -mt-4 aspect-[16/9] w-[calc(100%+2rem)] max-w-none rounded-lg object-cover transition-opacity group-hover:opacity-85"
-            widths={[480, 720, 960]}
-            sizes="(min-width: 64rem) 26rem, (min-width: 48rem) 50vw, 100vw"
-          />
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
+              'flex h-full flex-col gap-4 rounded-xl p-4',
+              article.href != null &&
+                'group hover:bg-muted/50 focus-visible:ring-ring/50 transition-colors focus-visible:ring-2 focus-visible:outline-none',
+            )}
+          >
+            <Image
+              src={article.image.src}
+              alt={article.image.alt}
+              class="-mx-4 -mt-4 aspect-[16/9] w-[calc(100%+2rem)] max-w-none rounded-lg object-cover transition-opacity group-hover:opacity-85"
+              widths={[480, 720, 960]}
+              sizes="(min-width: 64rem) 26rem, (min-width: 48rem) 50vw, 100vw"
+            />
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
import { Image } from 'astro:assets'
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  articles: {
    image: {
      src: ImageMetadata
      alt: string
    }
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
    <div class="flex max-w-2xl flex-col gap-4">
      <SectionTitle>{title}</SectionTitle>
      <p class="text-muted-foreground text-base leading-7">{description}</p>
    </div>

    <div class="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
      {articles.map((article) => {
        const Wrapper = article.href != null ? 'a' : 'div'
        return (
          <Wrapper
            href={article.href}
            class={cn(
              'flex h-full flex-col gap-4 rounded-xl p-4',
              article.href != null &&
                'group hover:bg-muted/50 focus-visible:ring-ring/50 transition-colors focus-visible:ring-2 focus-visible:outline-none',
            )}
          >
            <Image
              src={article.image.src}
              alt={article.image.alt}
              class="-mx-4 -mt-4 aspect-[16/9] w-[calc(100%+2rem)] max-w-none rounded-lg object-cover transition-opacity group-hover:opacity-85"
              widths={[480, 720, 960]}
              sizes="(min-width: 64rem) 26rem, (min-width: 48rem) 50vw, 100vw"
            />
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
import { Image } from 'astro:assets'
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  articles: {
    image: {
      src: ImageMetadata
      alt: string
    }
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
    <div class="flex max-w-2xl flex-col gap-4">
      <SectionTitle>{title}</SectionTitle>
      <p class="text-muted-foreground text-base leading-7">{description}</p>
    </div>

    <div class="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
      {articles.map((article) => {
        const Wrapper = article.href != null ? 'a' : 'div'
        return <Wrapper
          href={article.href}
          class={cn(
            'flex h-full flex-col gap-4 rounded-xl p-4',
            article.href != null &&
              'group hover:bg-muted/50 focus-visible:ring-ring/50 transition-colors focus-visible:ring-2 focus-visible:outline-none',
          )}
        >
          <Image
            src={article.image.src}
            alt={article.image.alt}
            class="-mx-4 -mt-4 aspect-[16/9] w-[calc(100%+2rem)] max-w-none rounded-lg object-cover transition-opacity group-hover:opacity-85"
            widths={[480, 720, 960]}
            sizes="(min-width: 64rem) 26rem, (min-width: 48rem) 50vw, 100vw"
          />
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
