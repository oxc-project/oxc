# externals/fulldev-ui/components/blocks/articles-2.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -101,47 +101,49 @@
 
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
-            widths={[480, 720]}
-            sizes="(min-width: 64rem) 26rem, (min-width: 48rem) 50vw, 100vw"
-          />
-          <div class="flex flex-col gap-2">
-            <p class="text-muted-foreground text-sm font-medium">
-              {article.category}
-            </p>
-            <h3 class="text-foreground line-clamp-2 text-lg leading-snug font-semibold">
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
+              widths={[480, 720]}
+              sizes="(min-width: 64rem) 26rem, (min-width: 48rem) 50vw, 100vw"
+            />
+            <div class="flex flex-col gap-2">
+              <p class="text-muted-foreground text-sm font-medium">
+                {article.category}
               </p>
+              <h3 class="text-foreground line-clamp-2 text-lg leading-snug font-semibold">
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
import { Badge } from '@/components/ui/badge'
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  featured: {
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
  }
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

const { class: className, title, description, featured, articles, ...props } = Astro.props

const FeaturedWrapper = featured.href != null ? 'a' : 'div'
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

    <FeaturedWrapper
      href={featured.href}
      class={cn(
        'grid gap-6 rounded-xl lg:grid-cols-2 lg:items-center lg:pr-4',
        featured.href != null &&
          'group hover:bg-muted/50 focus-visible:ring-ring/50 transition-colors focus-visible:ring-2 focus-visible:outline-none',
      )}
    >
      <Image
        src={featured.image.src}
        alt={featured.image.alt}
        class="aspect-[4/3] rounded-lg object-cover transition-opacity group-hover:opacity-85"
        widths={[640, 960, 1280]}
        sizes="(min-width: 80rem) 616px, (min-width: 64rem) 50vw, 100vw"
      />
      <div class="flex flex-col gap-4">
        <Badge variant="outline" class="w-fit">
          {featured.category}
        </Badge>
        <h3 class="text-foreground text-2xl leading-tight font-semibold sm:text-3xl">
          {featured.title}
        </h3>
        <p class="text-muted-foreground text-base leading-7">
          {featured.description}
        </p>
        <div class="flex items-center gap-3">
          <Avatar aria-hidden="true">
            <AvatarImage src={featured.author.image} />
            <AvatarFallback>{featured.author.initials}</AvatarFallback>
          </Avatar>
          <div class="flex flex-col">
            <p class="text-sm font-medium">{featured.author.name}</p>
            <p class="text-muted-foreground text-xs">{featured.author.date}</p>
          </div>
        </div>
      </div>
    </FeaturedWrapper>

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
              widths={[480, 720]}
              sizes="(min-width: 64rem) 26rem, (min-width: 48rem) 50vw, 100vw"
            />
            <div class="flex flex-col gap-2">
              <p class="text-muted-foreground text-sm font-medium">
                {article.category}
              </p>
              <h3 class="text-foreground line-clamp-2 text-lg leading-snug font-semibold">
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
import { Badge } from '@/components/ui/badge'
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  featured: {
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
  }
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

const { class: className, title, description, featured, articles, ...props } = Astro.props

const FeaturedWrapper = featured.href != null ? 'a' : 'div'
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

    <FeaturedWrapper
      href={featured.href}
      class={cn(
        'grid gap-6 rounded-xl lg:grid-cols-2 lg:items-center lg:pr-4',
        featured.href != null &&
          'group hover:bg-muted/50 focus-visible:ring-ring/50 transition-colors focus-visible:ring-2 focus-visible:outline-none',
      )}
    >
      <Image
        src={featured.image.src}
        alt={featured.image.alt}
        class="aspect-[4/3] rounded-lg object-cover transition-opacity group-hover:opacity-85"
        widths={[640, 960, 1280]}
        sizes="(min-width: 80rem) 616px, (min-width: 64rem) 50vw, 100vw"
      />
      <div class="flex flex-col gap-4">
        <Badge variant="outline" class="w-fit">
          {featured.category}
        </Badge>
        <h3 class="text-foreground text-2xl leading-tight font-semibold sm:text-3xl">
          {featured.title}
        </h3>
        <p class="text-muted-foreground text-base leading-7">
          {featured.description}
        </p>
        <div class="flex items-center gap-3">
          <Avatar aria-hidden="true">
            <AvatarImage src={featured.author.image} />
            <AvatarFallback>{featured.author.initials}</AvatarFallback>
          </Avatar>
          <div class="flex flex-col">
            <p class="text-sm font-medium">{featured.author.name}</p>
            <p class="text-muted-foreground text-xs">{featured.author.date}</p>
          </div>
        </div>
      </div>
    </FeaturedWrapper>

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
            widths={[480, 720]}
            sizes="(min-width: 64rem) 26rem, (min-width: 48rem) 50vw, 100vw"
          />
          <div class="flex flex-col gap-2">
            <p class="text-muted-foreground text-sm font-medium">
              {article.category}
            </p>
            <h3 class="text-foreground line-clamp-2 text-lg leading-snug font-semibold">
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
