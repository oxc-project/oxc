# externals/fulldev-ui/components/blocks/reviews-4.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -43,32 +43,36 @@
       <MarqueeToggle playLabel={labels.play} pauseLabel={labels.pause} />
     </SectionContainer>
     {rows
       .filter((row) => row.length > 0)
-      .map((row, index) => <MarqueeContent reverse={index % 2 === 1} class="py-1">
-        {row.map((item) => <MarqueeItem class="flex">
-          <Card class="w-[22rem]">
-            <CardContent class="flex flex-1 flex-col">
-              <figure class="flex flex-1 flex-col gap-3">
-                <Rating value={item.rating} aria-label={item.ratingLabel} />
-                <blockquote class="text-muted-foreground text-sm leading-relaxed">
-                  <p>{item.quote}</p>
-                </blockquote>
-                <figcaption class="mt-auto flex items-center gap-3 pt-1">
-                  <Avatar aria-hidden="true">
-                    <AvatarImage src={item.image} />
-                    <AvatarFallback>{item.initials}</AvatarFallback>
-                  </Avatar>
-                  <div>
-                    <p class="text-foreground text-sm font-medium">
-                      {item.name}
-                    </p>
-                    <p class="text-muted-foreground text-xs">{item.role}</p>
-                  </div>
-                </figcaption>
-              </figure>
-            </CardContent>
-          </Card>
-        </MarqueeItem>)}
-      </MarqueeContent>)}
+      .map((row, index) => (
+        <MarqueeContent reverse={index % 2 === 1} class="py-1">
+          {row.map((item) => (
+            <MarqueeItem class="flex">
+              <Card class="w-[22rem]">
+                <CardContent class="flex flex-1 flex-col">
+                  <figure class="flex flex-1 flex-col gap-3">
+                    <Rating value={item.rating} aria-label={item.ratingLabel} />
+                    <blockquote class="text-muted-foreground text-sm leading-relaxed">
+                      <p>{item.quote}</p>
+                    </blockquote>
+                    <figcaption class="mt-auto flex items-center gap-3 pt-1">
+                      <Avatar aria-hidden="true">
+                        <AvatarImage src={item.image} />
+                        <AvatarFallback>{item.initials}</AvatarFallback>
+                      </Avatar>
+                      <div>
+                        <p class="text-foreground text-sm font-medium">
+                          {item.name}
+                        </p>
+                        <p class="text-muted-foreground text-xs">{item.role}</p>
+                      </div>
+                    </figcaption>
+                  </figure>
+                </CardContent>
+              </Card>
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

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { Card, CardContent } from '@/components/ui/card'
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

const half = Math.ceil(reviews.length / 2)
const rows = [reviews.slice(0, half), reviews.slice(half)]
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-4 text-center">
    <SectionTitle>{title}</SectionTitle>
    <SectionDescription class="max-w-2xl">{description}</SectionDescription>
  </SectionContainer>
  <Marquee class="flex flex-col gap-6">
    <SectionContainer class="flex justify-end">
      <MarqueeToggle playLabel={labels.play} pauseLabel={labels.pause} />
    </SectionContainer>
    {rows
      .filter((row) => row.length > 0)
      .map((row, index) => (
        <MarqueeContent reverse={index % 2 === 1} class="py-1">
          {row.map((item) => (
            <MarqueeItem class="flex">
              <Card class="w-[22rem]">
                <CardContent class="flex flex-1 flex-col">
                  <figure class="flex flex-1 flex-col gap-3">
                    <Rating value={item.rating} aria-label={item.ratingLabel} />
                    <blockquote class="text-muted-foreground text-sm leading-relaxed">
                      <p>{item.quote}</p>
                    </blockquote>
                    <figcaption class="mt-auto flex items-center gap-3 pt-1">
                      <Avatar aria-hidden="true">
                        <AvatarImage src={item.image} />
                        <AvatarFallback>{item.initials}</AvatarFallback>
                      </Avatar>
                      <div>
                        <p class="text-foreground text-sm font-medium">
                          {item.name}
                        </p>
                        <p class="text-muted-foreground text-xs">{item.role}</p>
                      </div>
                    </figcaption>
                  </figure>
                </CardContent>
              </Card>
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

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar'
import { Card, CardContent } from '@/components/ui/card'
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

const half = Math.ceil(reviews.length / 2)
const rows = [reviews.slice(0, half), reviews.slice(half)]
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-4 text-center">
    <SectionTitle>{title}</SectionTitle>
    <SectionDescription class="max-w-2xl">{description}</SectionDescription>
  </SectionContainer>
  <Marquee class="flex flex-col gap-6">
    <SectionContainer class="flex justify-end">
      <MarqueeToggle playLabel={labels.play} pauseLabel={labels.pause} />
    </SectionContainer>
    {rows
      .filter((row) => row.length > 0)
      .map((row, index) => <MarqueeContent reverse={index % 2 === 1} class="py-1">
        {row.map((item) => <MarqueeItem class="flex">
          <Card class="w-[22rem]">
            <CardContent class="flex flex-1 flex-col">
              <figure class="flex flex-1 flex-col gap-3">
                <Rating value={item.rating} aria-label={item.ratingLabel} />
                <blockquote class="text-muted-foreground text-sm leading-relaxed">
                  <p>{item.quote}</p>
                </blockquote>
                <figcaption class="mt-auto flex items-center gap-3 pt-1">
                  <Avatar aria-hidden="true">
                    <AvatarImage src={item.image} />
                    <AvatarFallback>{item.initials}</AvatarFallback>
                  </Avatar>
                  <div>
                    <p class="text-foreground text-sm font-medium">
                      {item.name}
                    </p>
                    <p class="text-muted-foreground text-xs">{item.role}</p>
                  </div>
                </figcaption>
              </figure>
            </CardContent>
          </Card>
        </MarqueeItem>)}
      </MarqueeContent>)}
  </Marquee>
</Section>

`````
