# externals/fulldev-ui/components/blocks/products-4.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -46,38 +46,42 @@
           {description}
         </p>
       </div>
       <div class="flex flex-shrink-0 flex-wrap gap-3">
-        {buttons.map(({ href, label }) => <Button as="a" {href}>
-          {label}
-        </Button>)}
+        {buttons.map(({ href, label }) => (
+          <Button as="a" {href}>
+            {label}
+          </Button>
+        ))}
       </div>
     </div>
     <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
-      {products.map((product) => <Card>
-        <Image
-          src={product.image.src}
-          alt={product.image.alt}
-          class="aspect-[4/3] w-full object-cover"
-          widths={[320, 480, 640]}
-          sizes="(min-width: 80rem) 405px, (min-width: 64rem) 33vw, (min-width: 40rem) 50vw, 100vw"
-        />
-        <CardHeader>
-          <CardTitle as="h3">{product.title}</CardTitle>
-          <CardDescription>{product.description}</CardDescription>
-        </CardHeader>
-        <CardContent>
-          <Price>
-            <PriceValue
-              price={product.price.value}
-              compareAt={product.price.compareAt}
-              currency={product.price.currency}
-              {locale}
-              {discountLabel}
-            />
-            <PriceUnit>{product.price.unit}</PriceUnit>
-          </Price>
-        </CardContent>
-      </Card>)}
+      {products.map((product) => (
+        <Card>
+          <Image
+            src={product.image.src}
+            alt={product.image.alt}
+            class="aspect-[4/3] w-full object-cover"
+            widths={[320, 480, 640]}
+            sizes="(min-width: 80rem) 405px, (min-width: 64rem) 33vw, (min-width: 40rem) 50vw, 100vw"
+          />
+          <CardHeader>
+            <CardTitle as="h3">{product.title}</CardTitle>
+            <CardDescription>{product.description}</CardDescription>
+          </CardHeader>
+          <CardContent>
+            <Price>
+              <PriceValue
+                price={product.price.value}
+                compareAt={product.price.compareAt}
+                currency={product.price.currency}
+                {locale}
+                {discountLabel}
+              />
+              <PriceUnit>{product.price.unit}</PriceUnit>
+            </Price>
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
import { Image } from 'astro:assets'
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Price, PriceUnit, PriceValue } from '@/components/ui/price'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  buttons: {
    label: string
    href: string
  }[]
  locale?: string
  discountLabel?: string
  products: {
    image: {
      src: ImageMetadata
      alt: string
    }
    title: string
    description: string
    price: {
      value: number
      compareAt?: number
      currency: string
      unit: string
    }
  }[]
}

const { class: className, title, description, buttons, locale, discountLabel, products, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
      <div class="max-w-2xl">
        <SectionTitle>{title}</SectionTitle>
        <p class="text-muted-foreground mt-3 text-lg leading-8">
          {description}
        </p>
      </div>
      <div class="flex flex-shrink-0 flex-wrap gap-3">
        {buttons.map(({ href, label }) => (
          <Button as="a" {href}>
            {label}
          </Button>
        ))}
      </div>
    </div>
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {products.map((product) => (
        <Card>
          <Image
            src={product.image.src}
            alt={product.image.alt}
            class="aspect-[4/3] w-full object-cover"
            widths={[320, 480, 640]}
            sizes="(min-width: 80rem) 405px, (min-width: 64rem) 33vw, (min-width: 40rem) 50vw, 100vw"
          />
          <CardHeader>
            <CardTitle as="h3">{product.title}</CardTitle>
            <CardDescription>{product.description}</CardDescription>
          </CardHeader>
          <CardContent>
            <Price>
              <PriceValue
                price={product.price.value}
                compareAt={product.price.compareAt}
                currency={product.price.currency}
                {locale}
                {discountLabel}
              />
              <PriceUnit>{product.price.unit}</PriceUnit>
            </Price>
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
import { Image } from 'astro:assets'
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Price, PriceUnit, PriceValue } from '@/components/ui/price'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  buttons: {
    label: string
    href: string
  }[]
  locale?: string
  discountLabel?: string
  products: {
    image: {
      src: ImageMetadata
      alt: string
    }
    title: string
    description: string
    price: {
      value: number
      compareAt?: number
      currency: string
      unit: string
    }
  }[]
}

const { class: className, title, description, buttons, locale, discountLabel, products, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
      <div class="max-w-2xl">
        <SectionTitle>{title}</SectionTitle>
        <p class="text-muted-foreground mt-3 text-lg leading-8">
          {description}
        </p>
      </div>
      <div class="flex flex-shrink-0 flex-wrap gap-3">
        {buttons.map(({ href, label }) => <Button as="a" {href}>
          {label}
        </Button>)}
      </div>
    </div>
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {products.map((product) => <Card>
        <Image
          src={product.image.src}
          alt={product.image.alt}
          class="aspect-[4/3] w-full object-cover"
          widths={[320, 480, 640]}
          sizes="(min-width: 80rem) 405px, (min-width: 64rem) 33vw, (min-width: 40rem) 50vw, 100vw"
        />
        <CardHeader>
          <CardTitle as="h3">{product.title}</CardTitle>
          <CardDescription>{product.description}</CardDescription>
        </CardHeader>
        <CardContent>
          <Price>
            <PriceValue
              price={product.price.value}
              compareAt={product.price.compareAt}
              currency={product.price.currency}
              {locale}
              {discountLabel}
            />
            <PriceUnit>{product.price.unit}</PriceUnit>
          </Price>
        </CardContent>
      </Card>)}
    </div>
  </SectionContainer>
</Section>

`````
