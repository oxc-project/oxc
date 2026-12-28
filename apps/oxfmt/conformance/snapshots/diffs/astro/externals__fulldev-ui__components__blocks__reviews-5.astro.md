# externals/fulldev-ui/components/blocks/reviews-5.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -43,33 +43,37 @@
       <MarqueeToggle playLabel={labels.play} pauseLabel={labels.pause} />
     </SectionContainer>
     {rows
       .filter((row) => row.length > 0)
-      .map((row, index) => <MarqueeContent reverse={index % 2 === 1} class="py-1">
-        {row.map((item) => <MarqueeItem class="flex">
-          <figure class="bg-muted/50 flex w-[26rem] flex-col gap-4 rounded-2xl p-6">
-            <figcaption class="flex items-center justify-between gap-3">
-              <div class="flex items-center gap-3">
-                <Avatar size="lg" aria-hidden="true">
-                  <AvatarImage src={item.image} />
-                  <AvatarFallback>{item.initials}</AvatarFallback>
-                </Avatar>
-                <div>
-                  <p class="text-foreground text-sm font-semibold">
-                    {item.name}
-                  </p>
-                  <p class="text-muted-foreground text-xs">{item.role}</p>
+      .map((row, index) => (
+        <MarqueeContent reverse={index % 2 === 1} class="py-1">
+          {row.map((item) => (
+            <MarqueeItem class="flex">
+              <figure class="bg-muted/50 flex w-[26rem] flex-col gap-4 rounded-2xl p-6">
+                <figcaption class="flex items-center justify-between gap-3">
+                  <div class="flex items-center gap-3">
+                    <Avatar size="lg" aria-hidden="true">
+                      <AvatarImage src={item.image} />
+                      <AvatarFallback>{item.initials}</AvatarFallback>
+                    </Avatar>
+                    <div>
+                      <p class="text-foreground text-sm font-semibold">
+                        {item.name}
+                      </p>
+                      <p class="text-muted-foreground text-xs">{item.role}</p>
+                    </div>
+                  </div>
+                  <Rating value={item.rating} aria-label={item.ratingLabel} />
+                </figcaption>
+                <div class="flex gap-2.5">
+                  <QuoteIcon class="text-primary/30 mt-0.5 size-5 shrink-0" />
+                  <blockquote class="text-foreground/80 text-sm leading-relaxed">
+                    <p>{item.quote}</p>
+                  </blockquote>
                 </div>
-              </div>
-              <Rating value={item.rating} aria-label={item.ratingLabel} />
-            </figcaption>
-            <div class="flex gap-2.5">
-              <QuoteIcon class="text-primary/30 mt-0.5 size-5 shrink-0" />
-              <blockquote class="text-foreground/80 text-sm leading-relaxed">
-                <p>{item.quote}</p>
-              </blockquote>
-            </div>
-          </figure>
-        </MarqueeItem>)}
-      </MarqueeContent>)}
+              </figure>
+            </MarqueeItem>
+          ))}
+        </MarqueeContent>
+      ))}
   </Marquee>
 </Section>

`````

### Actual (oxfmt)

`````astro
---
import type { ImageMetadata } from 'astro'
import type { HTMLAttributes } from 'astro/types'
import QuoteIcon from '@lucide/astro/icons/quote'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { Marquee, MarqueeContent, MarqueeItem, MarqueeToggle } from '@/components/ui/marquee'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  labels: {
    play: string
    pause: string
  }
  reviews: {
    quote: string
    image?: ImageMetadata
    initials: string
    name: string
    role: string
    rating: number
    ratingLabel: string
  }[]
}

const { class: className, title, description, labels, reviews, ...props } = Astro.props

const third = Math.ceil(reviews.length / 3)
const rows = [reviews.slice(0, third), reviews.slice(third, third * 2), reviews.slice(third * 2)]
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-4 text-center">
    <SectionTitle>{title}</SectionTitle>
    <SectionDescription class="max-w-2xl">{description}</SectionDescription>
  </SectionContainer>
  <Marquee class="flex flex-col gap-5">
    <SectionContainer class="flex justify-end">
      <MarqueeToggle playLabel={labels.play} pauseLabel={labels.pause} />
    </SectionContainer>
    {rows
      .filter((row) => row.length > 0)
      .map((row, index) => (
        <MarqueeContent reverse={index % 2 === 1} class="py-1">
          {row.map((item) => (
            <MarqueeItem class="flex">
              <figure class="bg-muted/50 flex w-[26rem] flex-col gap-4 rounded-2xl p-6">
                <figcaption class="flex items-center justify-between gap-3">
                  <div class="flex items-center gap-3">
                    <Avatar size="lg" aria-hidden="true">
                      <AvatarImage src={item.image} />
                      <AvatarFallback>{item.initials}</AvatarFallback>
                    </Avatar>
                    <div>
                      <p class="text-foreground text-sm font-semibold">
                        {item.name}
                      </p>
                      <p class="text-muted-foreground text-xs">{item.role}</p>
                    </div>
                  </div>
                  <Rating value={item.rating} aria-label={item.ratingLabel} />
                </figcaption>
                <div class="flex gap-2.5">
                  <QuoteIcon class="text-primary/30 mt-0.5 size-5 shrink-0" />
                  <blockquote class="text-foreground/80 text-sm leading-relaxed">
                    <p>{item.quote}</p>
                  </blockquote>
                </div>
              </figure>
            </MarqueeItem>
          ))}
        </MarqueeContent>
      ))}
  </Marquee>
</Section>

`````

### Expected (prettier)

`````astro
---
import type { ImageMetadata } from 'astro'
import type { HTMLAttributes } from 'astro/types'
import QuoteIcon from '@lucide/astro/icons/quote'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { Marquee, MarqueeContent, MarqueeItem, MarqueeToggle } from '@/components/ui/marquee'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  labels: {
    play: string
    pause: string
  }
  reviews: {
    quote: string
    image?: ImageMetadata
    initials: string
    name: string
    role: string
    rating: number
    ratingLabel: string
  }[]
}

const { class: className, title, description, labels, reviews, ...props } = Astro.props

const third = Math.ceil(reviews.length / 3)
const rows = [reviews.slice(0, third), reviews.slice(third, third * 2), reviews.slice(third * 2)]
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-4 text-center">
    <SectionTitle>{title}</SectionTitle>
    <SectionDescription class="max-w-2xl">{description}</SectionDescription>
  </SectionContainer>
  <Marquee class="flex flex-col gap-5">
    <SectionContainer class="flex justify-end">
      <MarqueeToggle playLabel={labels.play} pauseLabel={labels.pause} />
    </SectionContainer>
    {rows
      .filter((row) => row.length > 0)
      .map((row, index) => <MarqueeContent reverse={index % 2 === 1} class="py-1">
        {row.map((item) => <MarqueeItem class="flex">
          <figure class="bg-muted/50 flex w-[26rem] flex-col gap-4 rounded-2xl p-6">
            <figcaption class="flex items-center justify-between gap-3">
              <div class="flex items-center gap-3">
                <Avatar size="lg" aria-hidden="true">
                  <AvatarImage src={item.image} />
                  <AvatarFallback>{item.initials}</AvatarFallback>
                </Avatar>
                <div>
                  <p class="text-foreground text-sm font-semibold">
                    {item.name}
                  </p>
                  <p class="text-muted-foreground text-xs">{item.role}</p>
                </div>
              </div>
              <Rating value={item.rating} aria-label={item.ratingLabel} />
            </figcaption>
            <div class="flex gap-2.5">
              <QuoteIcon class="text-primary/30 mt-0.5 size-5 shrink-0" />
              <blockquote class="text-foreground/80 text-sm leading-relaxed">
                <p>{item.quote}</p>
              </blockquote>
            </div>
          </figure>
        </MarqueeItem>)}
      </MarqueeContent>)}
  </Marquee>
</Section>

`````
