# externals/fulldev-ui/components/blocks/products-3.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -32,25 +32,27 @@
       <Badge variant="secondary">{badge}</Badge>
       <SectionTitle class="mt-4">{title}</SectionTitle>
     </div>
     <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
-      {products.map((product) => <Card class="text-center">
-        <CardHeader>
-          <Price class="justify-center">
-            <PriceValue
-              class="text-3xl font-semibold"
-              price={product.price.value}
-              compareAt={product.price.compareAt}
-              currency={product.price.currency}
-              {locale}
-              {discountLabel}
-            />
-          </Price>
-        </CardHeader>
-        <CardContent class="flex flex-col gap-2">
-          <CardTitle as="h3">{product.title}</CardTitle>
-          <CardDescription>{product.description}</CardDescription>
-        </CardContent>
-      </Card>)}
+      {products.map((product) => (
+        <Card class="text-center">
+          <CardHeader>
+            <Price class="justify-center">
+              <PriceValue
+                class="text-3xl font-semibold"
+                price={product.price.value}
+                compareAt={product.price.compareAt}
+                currency={product.price.currency}
+                {locale}
+                {discountLabel}
+              />
+            </Price>
+          </CardHeader>
+          <CardContent class="flex flex-col gap-2">
+            <CardTitle as="h3">{product.title}</CardTitle>
+            <CardDescription>{product.description}</CardDescription>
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
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Badge } from '@/components/ui/badge'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Price, PriceValue } from '@/components/ui/price'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  locale?: string
  discountLabel?: string
  products: {
    title: string
    description: string
    price: {
      value: number
      compareAt?: number
      currency: string
    }
  }[]
}

const { class: className, badge, title, locale, discountLabel, products, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="mx-auto max-w-2xl text-center">
      <Badge variant="secondary">{badge}</Badge>
      <SectionTitle class="mt-4">{title}</SectionTitle>
    </div>
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {products.map((product) => (
        <Card class="text-center">
          <CardHeader>
            <Price class="justify-center">
              <PriceValue
                class="text-3xl font-semibold"
                price={product.price.value}
                compareAt={product.price.compareAt}
                currency={product.price.currency}
                {locale}
                {discountLabel}
              />
            </Price>
          </CardHeader>
          <CardContent class="flex flex-col gap-2">
            <CardTitle as="h3">{product.title}</CardTitle>
            <CardDescription>{product.description}</CardDescription>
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
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Badge } from '@/components/ui/badge'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Price, PriceValue } from '@/components/ui/price'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  locale?: string
  discountLabel?: string
  products: {
    title: string
    description: string
    price: {
      value: number
      compareAt?: number
      currency: string
    }
  }[]
}

const { class: className, badge, title, locale, discountLabel, products, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="mx-auto max-w-2xl text-center">
      <Badge variant="secondary">{badge}</Badge>
      <SectionTitle class="mt-4">{title}</SectionTitle>
    </div>
    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {products.map((product) => <Card class="text-center">
        <CardHeader>
          <Price class="justify-center">
            <PriceValue
              class="text-3xl font-semibold"
              price={product.price.value}
              compareAt={product.price.compareAt}
              currency={product.price.currency}
              {locale}
              {discountLabel}
            />
          </Price>
        </CardHeader>
        <CardContent class="flex flex-col gap-2">
          <CardTitle as="h3">{product.title}</CardTitle>
          <CardDescription>{product.description}</CardDescription>
        </CardContent>
      </Card>)}
    </div>
  </SectionContainer>
</Section>

`````
