# externals/fulldev-ui/components/blocks/pricing-3.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -60,12 +60,14 @@
           <PriceUnit>{offer.price.unit}</PriceUnit>
         </Price>
         <Separator />
         <ul class="flex flex-col gap-3">
-          {offer.features.map((feature) => <li class="flex items-start gap-3 text-sm">
-            <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
-            {feature}
-          </li>)}
+          {offer.features.map((feature) => (
+            <li class="flex items-start gap-3 text-sm">
+              <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
+              {feature}
+            </li>
+          ))}
         </ul>
       </CardContent>
       <CardFooter>
         <Button as="a" href={offer.button.href} class="w-full">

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
  badge: string
  title: string
  description: string
  locale?: string
  discountLabel?: string
  offer: {
    name: string
    description: string
    price: {
      value: number
      compareAt?: number
      currency: string
      unit: string
    }
    features: string[]
    button: {
      label: string
      href: string
    }
  }
}

const { class: className, badge, title, description, locale, discountLabel, offer, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-8 text-center">
    <div class="flex max-w-2xl flex-col items-center gap-4">
      <Badge variant="secondary">{badge}</Badge>
      <SectionTitle>{title}</SectionTitle>
      <SectionDescription>{description}</SectionDescription>
    </div>
    <Card class="ring-primary w-full max-w-md ring-2">
      <CardHeader class="text-left">
        <CardTitle as="h3">{offer.name}</CardTitle>
        <CardDescription>{offer.description}</CardDescription>
      </CardHeader>
      <CardContent class="flex flex-col gap-6 text-left">
        <Price>
          <PriceValue
            price={offer.price.value}
            compareAt={offer.price.compareAt}
            currency={offer.price.currency}
            {locale}
            {discountLabel}
          />
          <PriceUnit>{offer.price.unit}</PriceUnit>
        </Price>
        <Separator />
        <ul class="flex flex-col gap-3">
          {offer.features.map((feature) => (
            <li class="flex items-start gap-3 text-sm">
              <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
              {feature}
            </li>
          ))}
        </ul>
      </CardContent>
      <CardFooter>
        <Button as="a" href={offer.button.href} class="w-full">
          {offer.button.label}
        </Button>
      </CardFooter>
    </Card>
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
  badge: string
  title: string
  description: string
  locale?: string
  discountLabel?: string
  offer: {
    name: string
    description: string
    price: {
      value: number
      compareAt?: number
      currency: string
      unit: string
    }
    features: string[]
    button: {
      label: string
      href: string
    }
  }
}

const { class: className, badge, title, description, locale, discountLabel, offer, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-8 text-center">
    <div class="flex max-w-2xl flex-col items-center gap-4">
      <Badge variant="secondary">{badge}</Badge>
      <SectionTitle>{title}</SectionTitle>
      <SectionDescription>{description}</SectionDescription>
    </div>
    <Card class="ring-primary w-full max-w-md ring-2">
      <CardHeader class="text-left">
        <CardTitle as="h3">{offer.name}</CardTitle>
        <CardDescription>{offer.description}</CardDescription>
      </CardHeader>
      <CardContent class="flex flex-col gap-6 text-left">
        <Price>
          <PriceValue
            price={offer.price.value}
            compareAt={offer.price.compareAt}
            currency={offer.price.currency}
            {locale}
            {discountLabel}
          />
          <PriceUnit>{offer.price.unit}</PriceUnit>
        </Price>
        <Separator />
        <ul class="flex flex-col gap-3">
          {offer.features.map((feature) => <li class="flex items-start gap-3 text-sm">
            <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
            {feature}
          </li>)}
        </ul>
      </CardContent>
      <CardFooter>
        <Button as="a" href={offer.button.href} class="w-full">
          {offer.button.label}
        </Button>
      </CardFooter>
    </Card>
  </SectionContainer>
</Section>

`````
