# externals/fulldev-ui/components/blocks/products-2.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -33,28 +33,30 @@
       <Badge variant="secondary">{badge}</Badge>
       <SectionTitle class="mt-4">{title}</SectionTitle>
     </div>
     <div class="grid gap-3">
-      {products.map((item) => <div>
-        <Separator />
-        <div class="flex flex-col gap-4 py-5 md:flex-row md:items-center md:justify-between">
-          <div class="flex flex-col gap-1 md:max-w-lg">
-            <h3 class="text-base font-medium">{item.title}</h3>
-            <p class="text-muted-foreground text-sm leading-6">
-              {item.description}
-            </p>
+      {products.map((item) => (
+        <div>
+          <Separator />
+          <div class="flex flex-col gap-4 py-5 md:flex-row md:items-center md:justify-between">
+            <div class="flex flex-col gap-1 md:max-w-lg">
+              <h3 class="text-base font-medium">{item.title}</h3>
+              <p class="text-muted-foreground text-sm leading-6">
+                {item.description}
+              </p>
+            </div>
+            <Price>
+              <PriceValue
+                price={item.price.value}
+                compareAt={item.price.compareAt}
+                currency={item.price.currency}
+                {locale}
+                {discountLabel}
+              />
+              <PriceUnit>{item.price.unit}</PriceUnit>
+            </Price>
           </div>
-          <Price>
-            <PriceValue
-              price={item.price.value}
-              compareAt={item.price.compareAt}
-              currency={item.price.currency}
-              {locale}
-              {discountLabel}
-            />
-            <PriceUnit>{item.price.unit}</PriceUnit>
-          </Price>
         </div>
-      </div>)}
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
import { Price, PriceUnit, PriceValue } from '@/components/ui/price'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'
import { Separator } from '@/components/ui/separator'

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
      unit: string
    }
  }[]
}

const { class: className, badge, title, locale, discountLabel, products, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="max-w-2xl">
      <Badge variant="secondary">{badge}</Badge>
      <SectionTitle class="mt-4">{title}</SectionTitle>
    </div>
    <div class="grid gap-3">
      {products.map((item) => (
        <div>
          <Separator />
          <div class="flex flex-col gap-4 py-5 md:flex-row md:items-center md:justify-between">
            <div class="flex flex-col gap-1 md:max-w-lg">
              <h3 class="text-base font-medium">{item.title}</h3>
              <p class="text-muted-foreground text-sm leading-6">
                {item.description}
              </p>
            </div>
            <Price>
              <PriceValue
                price={item.price.value}
                compareAt={item.price.compareAt}
                currency={item.price.currency}
                {locale}
                {discountLabel}
              />
              <PriceUnit>{item.price.unit}</PriceUnit>
            </Price>
          </div>
        </div>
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
import { Price, PriceUnit, PriceValue } from '@/components/ui/price'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'
import { Separator } from '@/components/ui/separator'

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
      unit: string
    }
  }[]
}

const { class: className, badge, title, locale, discountLabel, products, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="max-w-2xl">
      <Badge variant="secondary">{badge}</Badge>
      <SectionTitle class="mt-4">{title}</SectionTitle>
    </div>
    <div class="grid gap-3">
      {products.map((item) => <div>
        <Separator />
        <div class="flex flex-col gap-4 py-5 md:flex-row md:items-center md:justify-between">
          <div class="flex flex-col gap-1 md:max-w-lg">
            <h3 class="text-base font-medium">{item.title}</h3>
            <p class="text-muted-foreground text-sm leading-6">
              {item.description}
            </p>
          </div>
          <Price>
            <PriceValue
              price={item.price.value}
              compareAt={item.price.compareAt}
              currency={item.price.currency}
              {locale}
              {discountLabel}
            />
            <PriceUnit>{item.price.unit}</PriceUnit>
          </Price>
        </div>
      </div>)}
    </div>
  </SectionContainer>
</Section>

`````
