# externals/fulldev-ui/components/blocks/reviews-3.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -46,27 +46,29 @@
       opts={{ loop: true }}
       class="mx-auto w-[calc(100%-6rem)] max-w-3xl"
     >
       <CarouselContent>
-        {reviews.map((item) => <CarouselItem aria-roledescription={labels.slide}>
-          <figure class="flex flex-col items-center gap-6 px-4 py-8 text-center">
-            <QuoteIcon class="text-primary size-10" />
-            <Rating value={item.rating} aria-label={item.ratingLabel} />
-            <blockquote class="text-foreground text-xl leading-relaxed font-medium text-balance sm:text-2xl">
-              <p>{item.quote}</p>
-            </blockquote>
-            <figcaption class="flex items-center gap-3 pt-2">
-              <Avatar size="lg" aria-hidden="true">
-                <AvatarImage src={item.image} />
-                <AvatarFallback>{item.initials}</AvatarFallback>
-              </Avatar>
-              <div class="text-left">
-                <p class="text-foreground text-sm font-medium">{item.name}</p>
-                <p class="text-muted-foreground text-xs">{item.role}</p>
-              </div>
-            </figcaption>
-          </figure>
-        </CarouselItem>)}
+        {reviews.map((item) => (
+          <CarouselItem aria-roledescription={labels.slide}>
+            <figure class="flex flex-col items-center gap-6 px-4 py-8 text-center">
+              <QuoteIcon class="text-primary size-10" />
+              <Rating value={item.rating} aria-label={item.ratingLabel} />
+              <blockquote class="text-foreground text-xl leading-relaxed font-medium text-balance sm:text-2xl">
+                <p>{item.quote}</p>
+              </blockquote>
+              <figcaption class="flex items-center gap-3 pt-2">
+                <Avatar size="lg" aria-hidden="true">
+                  <AvatarImage src={item.image} />
+                  <AvatarFallback>{item.initials}</AvatarFallback>
+                </Avatar>
+                <div class="text-left">
+                  <p class="text-foreground text-sm font-medium">{item.name}</p>
+                  <p class="text-muted-foreground text-xs">{item.role}</p>
+                </div>
+              </figcaption>
+            </figure>
+          </CarouselItem>
+        ))}
       </CarouselContent>
       <CarouselPrevious>
         <ChevronLeftIcon aria-hidden="true" />
         <span class="sr-only">{labels.previous}</span>

`````

### Actual (oxfmt)

`````astro
---
import type { ImageMetadata } from 'astro'
import type { HTMLAttributes } from 'astro/types'
import ChevronLeftIcon from '@lucide/astro/icons/chevron-left'
import ChevronRightIcon from '@lucide/astro/icons/chevron-right'
import QuoteIcon from '@lucide/astro/icons/quote'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious } from '@/components/ui/carousel'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  labels: {
    previous: string
    next: string
    carousel: string
    slide: string
  }
  reviews: {
    rating: number
    ratingLabel: string
    quote: string
    image?: ImageMetadata
    initials: string
    name: string
    role: string
  }[]
}

const { class: className, title, description, labels, reviews, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-4 text-center">
    <SectionTitle>{title}</SectionTitle>
    <SectionDescription class="max-w-2xl">{description}</SectionDescription>
  </SectionContainer>
  <SectionContainer>
    <Carousel
      aria-label={title}
      aria-roledescription={labels.carousel}
      opts={{ loop: true }}
      class="mx-auto w-[calc(100%-6rem)] max-w-3xl"
    >
      <CarouselContent>
        {reviews.map((item) => (
          <CarouselItem aria-roledescription={labels.slide}>
            <figure class="flex flex-col items-center gap-6 px-4 py-8 text-center">
              <QuoteIcon class="text-primary size-10" />
              <Rating value={item.rating} aria-label={item.ratingLabel} />
              <blockquote class="text-foreground text-xl leading-relaxed font-medium text-balance sm:text-2xl">
                <p>{item.quote}</p>
              </blockquote>
              <figcaption class="flex items-center gap-3 pt-2">
                <Avatar size="lg" aria-hidden="true">
                  <AvatarImage src={item.image} />
                  <AvatarFallback>{item.initials}</AvatarFallback>
                </Avatar>
                <div class="text-left">
                  <p class="text-foreground text-sm font-medium">{item.name}</p>
                  <p class="text-muted-foreground text-xs">{item.role}</p>
                </div>
              </figcaption>
            </figure>
          </CarouselItem>
        ))}
      </CarouselContent>
      <CarouselPrevious>
        <ChevronLeftIcon aria-hidden="true" />
        <span class="sr-only">{labels.previous}</span>
      </CarouselPrevious>
      <CarouselNext>
        <ChevronRightIcon aria-hidden="true" />
        <span class="sr-only">{labels.next}</span>
      </CarouselNext>
    </Carousel>
  </SectionContainer>
</Section>

`````

### Expected (prettier)

`````astro
---
import type { ImageMetadata } from 'astro'
import type { HTMLAttributes } from 'astro/types'
import ChevronLeftIcon from '@lucide/astro/icons/chevron-left'
import ChevronRightIcon from '@lucide/astro/icons/chevron-right'
import QuoteIcon from '@lucide/astro/icons/quote'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious } from '@/components/ui/carousel'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  labels: {
    previous: string
    next: string
    carousel: string
    slide: string
  }
  reviews: {
    rating: number
    ratingLabel: string
    quote: string
    image?: ImageMetadata
    initials: string
    name: string
    role: string
  }[]
}

const { class: className, title, description, labels, reviews, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-4 text-center">
    <SectionTitle>{title}</SectionTitle>
    <SectionDescription class="max-w-2xl">{description}</SectionDescription>
  </SectionContainer>
  <SectionContainer>
    <Carousel
      aria-label={title}
      aria-roledescription={labels.carousel}
      opts={{ loop: true }}
      class="mx-auto w-[calc(100%-6rem)] max-w-3xl"
    >
      <CarouselContent>
        {reviews.map((item) => <CarouselItem aria-roledescription={labels.slide}>
          <figure class="flex flex-col items-center gap-6 px-4 py-8 text-center">
            <QuoteIcon class="text-primary size-10" />
            <Rating value={item.rating} aria-label={item.ratingLabel} />
            <blockquote class="text-foreground text-xl leading-relaxed font-medium text-balance sm:text-2xl">
              <p>{item.quote}</p>
            </blockquote>
            <figcaption class="flex items-center gap-3 pt-2">
              <Avatar size="lg" aria-hidden="true">
                <AvatarImage src={item.image} />
                <AvatarFallback>{item.initials}</AvatarFallback>
              </Avatar>
              <div class="text-left">
                <p class="text-foreground text-sm font-medium">{item.name}</p>
                <p class="text-muted-foreground text-xs">{item.role}</p>
              </div>
            </figcaption>
          </figure>
        </CarouselItem>)}
      </CarouselContent>
      <CarouselPrevious>
        <ChevronLeftIcon aria-hidden="true" />
        <span class="sr-only">{labels.previous}</span>
      </CarouselPrevious>
      <CarouselNext>
        <ChevronRightIcon aria-hidden="true" />
        <span class="sr-only">{labels.next}</span>
      </CarouselNext>
    </Carousel>
  </SectionContainer>
</Section>

`````
