# externals/fulldev-ui/components/blocks/pricing-1.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -47,40 +47,44 @@
   <SectionContainer>
     <div
       class="mx-auto grid w-full justify-center gap-6 sm:grid-cols-2 lg:grid-cols-[repeat(auto-fit,minmax(16rem,18rem))]"
     >
-      {plans.map((plan) => <Card class={cn('flex flex-col', plan.featured && 'ring-primary ring-2')}>
-        <CardHeader>
-          <div class="flex items-center gap-2">
-            <CardTitle as="h3">{plan.name}</CardTitle>
-            {plan.featured && <Badge>{featuredLabel}</Badge>}
-          </div>
-          <CardDescription>{plan.description}</CardDescription>
-        </CardHeader>
-        <CardContent class="flex flex-col gap-6">
-          <Price>
-            <PriceValue
-              price={plan.price.value}
-              compareAt={plan.price.compareAt}
-              currency={plan.price.currency}
-              {locale}
-              {discountLabel}
-            />
-            <PriceUnit>{plan.price.unit}</PriceUnit>
-          </Price>
-          <Separator />
-          <ul class="flex flex-col gap-3">
-            {plan.features.map((feature) => <li class="flex items-start gap-3 text-sm">
-              <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
-              {feature}
-            </li>)}
-          </ul>
-        </CardContent>
-        <CardFooter class="mt-auto">
-          <Button as="a" href={plan.button.href} variant={plan.featured ? 'default' : 'outline'} class="w-full">
-            {plan.button.label}
-          </Button>
-        </CardFooter>
-      </Card>)}
+      {plans.map((plan) => (
+        <Card class={cn('flex flex-col', plan.featured && 'ring-primary ring-2')}>
+          <CardHeader>
+            <div class="flex items-center gap-2">
+              <CardTitle as="h3">{plan.name}</CardTitle>
+              {plan.featured && <Badge>{featuredLabel}</Badge>}
+            </div>
+            <CardDescription>{plan.description}</CardDescription>
+          </CardHeader>
+          <CardContent class="flex flex-col gap-6">
+            <Price>
+              <PriceValue
+                price={plan.price.value}
+                compareAt={plan.price.compareAt}
+                currency={plan.price.currency}
+                {locale}
+                {discountLabel}
+              />
+              <PriceUnit>{plan.price.unit}</PriceUnit>
+            </Price>
+            <Separator />
+            <ul class="flex flex-col gap-3">
+              {plan.features.map((feature) => (
+                <li class="flex items-start gap-3 text-sm">
+                  <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
+                  {feature}
+                </li>
+              ))}
+            </ul>
+          </CardContent>
+          <CardFooter class="mt-auto">
+            <Button as="a" href={plan.button.href} variant={plan.featured ? 'default' : 'outline'} class="w-full">
+              {plan.button.label}
+            </Button>
+          </CardFooter>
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
import { CheckIcon } from '@lucide/astro'

import { cn } from '@/lib/utils'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card'
import { Price, PriceUnit, PriceValue } from '@/components/ui/price'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'
import { Separator } from '@/components/ui/separator'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  featuredLabel: string
  locale?: string
  discountLabel?: string
  plans: {
    name: string
    description: string
    price: {
      value: number
      compareAt?: number
      currency: string
      unit: string
    }
    featured?: boolean
    features: string[]
    button: {
      label: string
      href: string
    }
  }[]
}

const { class: className, title, description, featuredLabel, locale, discountLabel, plans, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-8 text-center">
    <div class="flex max-w-2xl flex-col items-center gap-4">
      <SectionTitle>{title}</SectionTitle>
      <SectionDescription>{description}</SectionDescription>
    </div>
  </SectionContainer>
  <SectionContainer>
    <div
      class="mx-auto grid w-full justify-center gap-6 sm:grid-cols-2 lg:grid-cols-[repeat(auto-fit,minmax(16rem,18rem))]"
    >
      {plans.map((plan) => (
        <Card class={cn('flex flex-col', plan.featured && 'ring-primary ring-2')}>
          <CardHeader>
            <div class="flex items-center gap-2">
              <CardTitle as="h3">{plan.name}</CardTitle>
              {plan.featured && <Badge>{featuredLabel}</Badge>}
            </div>
            <CardDescription>{plan.description}</CardDescription>
          </CardHeader>
          <CardContent class="flex flex-col gap-6">
            <Price>
              <PriceValue
                price={plan.price.value}
                compareAt={plan.price.compareAt}
                currency={plan.price.currency}
                {locale}
                {discountLabel}
              />
              <PriceUnit>{plan.price.unit}</PriceUnit>
            </Price>
            <Separator />
            <ul class="flex flex-col gap-3">
              {plan.features.map((feature) => (
                <li class="flex items-start gap-3 text-sm">
                  <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
                  {feature}
                </li>
              ))}
            </ul>
          </CardContent>
          <CardFooter class="mt-auto">
            <Button as="a" href={plan.button.href} variant={plan.featured ? 'default' : 'outline'} class="w-full">
              {plan.button.label}
            </Button>
          </CardFooter>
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
import { CheckIcon } from '@lucide/astro'

import { cn } from '@/lib/utils'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card'
import { Price, PriceUnit, PriceValue } from '@/components/ui/price'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'
import { Separator } from '@/components/ui/separator'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  featuredLabel: string
  locale?: string
  discountLabel?: string
  plans: {
    name: string
    description: string
    price: {
      value: number
      compareAt?: number
      currency: string
      unit: string
    }
    featured?: boolean
    features: string[]
    button: {
      label: string
      href: string
    }
  }[]
}

const { class: className, title, description, featuredLabel, locale, discountLabel, plans, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-8 text-center">
    <div class="flex max-w-2xl flex-col items-center gap-4">
      <SectionTitle>{title}</SectionTitle>
      <SectionDescription>{description}</SectionDescription>
    </div>
  </SectionContainer>
  <SectionContainer>
    <div
      class="mx-auto grid w-full justify-center gap-6 sm:grid-cols-2 lg:grid-cols-[repeat(auto-fit,minmax(16rem,18rem))]"
    >
      {plans.map((plan) => <Card class={cn('flex flex-col', plan.featured && 'ring-primary ring-2')}>
        <CardHeader>
          <div class="flex items-center gap-2">
            <CardTitle as="h3">{plan.name}</CardTitle>
            {plan.featured && <Badge>{featuredLabel}</Badge>}
          </div>
          <CardDescription>{plan.description}</CardDescription>
        </CardHeader>
        <CardContent class="flex flex-col gap-6">
          <Price>
            <PriceValue
              price={plan.price.value}
              compareAt={plan.price.compareAt}
              currency={plan.price.currency}
              {locale}
              {discountLabel}
            />
            <PriceUnit>{plan.price.unit}</PriceUnit>
          </Price>
          <Separator />
          <ul class="flex flex-col gap-3">
            {plan.features.map((feature) => <li class="flex items-start gap-3 text-sm">
              <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
              {feature}
            </li>)}
          </ul>
        </CardContent>
        <CardFooter class="mt-auto">
          <Button as="a" href={plan.button.href} variant={plan.featured ? 'default' : 'outline'} class="w-full">
            {plan.button.label}
          </Button>
        </CardFooter>
      </Card>)}
    </div>
  </SectionContainer>
</Section>

`````
