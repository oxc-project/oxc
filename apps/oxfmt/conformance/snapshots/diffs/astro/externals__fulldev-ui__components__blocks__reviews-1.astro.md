# externals/fulldev-ui/components/blocks/reviews-1.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -32,30 +32,32 @@
     <SectionDescription class="max-w-2xl">{description}</SectionDescription>
   </SectionContainer>
   <SectionContainer>
     <div class="grid gap-6 md:grid-cols-3">
-      {reviews.map((item) => <Card>
-        <CardContent class="flex flex-1 flex-col">
-          <figure class="flex flex-1 flex-col gap-4">
-            <div class="flex items-center justify-between">
-              <Rating value={item.rating} aria-label={item.ratingLabel} />
-              <QuoteIcon class="text-muted-foreground/20 size-6" />
-            </div>
-            <blockquote class="text-muted-foreground text-sm leading-relaxed">
-              <p>{item.quote}</p>
-            </blockquote>
-            <figcaption class="mt-auto flex items-center gap-3 pt-2">
-              <Avatar size="lg" aria-hidden="true">
-                <AvatarImage src={item.image} />
-                <AvatarFallback>{item.initials}</AvatarFallback>
-              </Avatar>
-              <div>
-                <p class="text-foreground text-sm font-medium">{item.name}</p>
-                <p class="text-muted-foreground text-xs">{item.role}</p>
+      {reviews.map((item) => (
+        <Card>
+          <CardContent class="flex flex-1 flex-col">
+            <figure class="flex flex-1 flex-col gap-4">
+              <div class="flex items-center justify-between">
+                <Rating value={item.rating} aria-label={item.ratingLabel} />
+                <QuoteIcon class="text-muted-foreground/20 size-6" />
               </div>
-            </figcaption>
-          </figure>
-        </CardContent>
-      </Card>)}
+              <blockquote class="text-muted-foreground text-sm leading-relaxed">
+                <p>{item.quote}</p>
+              </blockquote>
+              <figcaption class="mt-auto flex items-center gap-3 pt-2">
+                <Avatar size="lg" aria-hidden="true">
+                  <AvatarImage src={item.image} />
+                  <AvatarFallback>{item.initials}</AvatarFallback>
+                </Avatar>
+                <div>
+                  <p class="text-foreground text-sm font-medium">{item.name}</p>
+                  <p class="text-muted-foreground text-xs">{item.role}</p>
+                </div>
+              </figcaption>
+            </figure>
+          </CardContent>
+        </Card>
+      ))}
     </div>
   </SectionContainer>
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
import { Card, CardContent } from '@/components/ui/card'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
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

const { class: className, title, description, reviews, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-4 text-center">
    <SectionTitle>{title}</SectionTitle>
    <SectionDescription class="max-w-2xl">{description}</SectionDescription>
  </SectionContainer>
  <SectionContainer>
    <div class="grid gap-6 md:grid-cols-3">
      {reviews.map((item) => (
        <Card>
          <CardContent class="flex flex-1 flex-col">
            <figure class="flex flex-1 flex-col gap-4">
              <div class="flex items-center justify-between">
                <Rating value={item.rating} aria-label={item.ratingLabel} />
                <QuoteIcon class="text-muted-foreground/20 size-6" />
              </div>
              <blockquote class="text-muted-foreground text-sm leading-relaxed">
                <p>{item.quote}</p>
              </blockquote>
              <figcaption class="mt-auto flex items-center gap-3 pt-2">
                <Avatar size="lg" aria-hidden="true">
                  <AvatarImage src={item.image} />
                  <AvatarFallback>{item.initials}</AvatarFallback>
                </Avatar>
                <div>
                  <p class="text-foreground text-sm font-medium">{item.name}</p>
                  <p class="text-muted-foreground text-xs">{item.role}</p>
                </div>
              </figcaption>
            </figure>
          </CardContent>
        </Card>
      ))}
    </div>
  </SectionContainer>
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
import { Card, CardContent } from '@/components/ui/card'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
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

const { class: className, title, description, reviews, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-4 text-center">
    <SectionTitle>{title}</SectionTitle>
    <SectionDescription class="max-w-2xl">{description}</SectionDescription>
  </SectionContainer>
  <SectionContainer>
    <div class="grid gap-6 md:grid-cols-3">
      {reviews.map((item) => <Card>
        <CardContent class="flex flex-1 flex-col">
          <figure class="flex flex-1 flex-col gap-4">
            <div class="flex items-center justify-between">
              <Rating value={item.rating} aria-label={item.ratingLabel} />
              <QuoteIcon class="text-muted-foreground/20 size-6" />
            </div>
            <blockquote class="text-muted-foreground text-sm leading-relaxed">
              <p>{item.quote}</p>
            </blockquote>
            <figcaption class="mt-auto flex items-center gap-3 pt-2">
              <Avatar size="lg" aria-hidden="true">
                <AvatarImage src={item.image} />
                <AvatarFallback>{item.initials}</AvatarFallback>
              </Avatar>
              <div>
                <p class="text-foreground text-sm font-medium">{item.name}</p>
                <p class="text-muted-foreground text-xs">{item.role}</p>
              </div>
            </figcaption>
          </figure>
        </CardContent>
      </Card>)}
    </div>
  </SectionContainer>
</Section>

`````
