# externals/fulldev-ui/components/blocks/product-1.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -77,11 +77,13 @@
         <PriceUnit>{price.unit}</PriceUnit>
       </Price>
       <p class="border-y py-4 text-sm leading-7">{note}</p>
       <div class="flex flex-wrap gap-3">
-        {buttons.map(({ href, label }, index) => <Button as="a" {href} variant={index === 0 ? 'default' : 'outline'}>
-          {label}
-        </Button>)}
+        {buttons.map(({ href, label }, index) => (
+          <Button as="a" {href} variant={index === 0 ? 'default' : 'outline'}>
+            {label}
+          </Button>
+        ))}
       </div>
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
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Price, PriceUnit, PriceValue } from '@/components/ui/price'
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  description: string
  image: {
    src: ImageMetadata
    alt: string
  }
  price: {
    value: number
    compareAt?: number
    currency: string
    unit: string
  }
  locale?: string
  discountLabel?: string
  note: string
  buttons: {
    label: string
    href: string
  }[]
}

const {
  class: className,
  badge,
  title,
  description,
  image,
  price,
  locale,
  discountLabel,
  note,
  buttons,
  ...props
} = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="grid gap-8 lg:grid-cols-2 lg:items-center">
    <Image
      src={image.src}
      alt={image.alt}
      class="aspect-[16/11] w-full rounded-lg object-cover"
      widths={[640, 960, 1280]}
      sizes="(min-width: 80rem) 608px, (min-width: 64rem) 50vw, 100vw"
      loading="eager"
      fetchpriority="high"
    />
    <div class="flex flex-col gap-5">
      <Badge variant="secondary" class="w-fit">
        {badge}
      </Badge>
      <h1 class="text-4xl font-semibold tracking-tight text-balance sm:text-5xl">
        {title}
      </h1>
      <p class="text-muted-foreground text-lg leading-8">{description}</p>
      <Price>
        <PriceValue
          price={price.value}
          compareAt={price.compareAt}
          currency={price.currency}
          {locale}
          {discountLabel}
        />
        <PriceUnit>{price.unit}</PriceUnit>
      </Price>
      <p class="border-y py-4 text-sm leading-7">{note}</p>
      <div class="flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => (
          <Button as="a" {href} variant={index === 0 ? 'default' : 'outline'}>
            {label}
          </Button>
        ))}
      </div>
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
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Price, PriceUnit, PriceValue } from '@/components/ui/price'
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  description: string
  image: {
    src: ImageMetadata
    alt: string
  }
  price: {
    value: number
    compareAt?: number
    currency: string
    unit: string
  }
  locale?: string
  discountLabel?: string
  note: string
  buttons: {
    label: string
    href: string
  }[]
}

const {
  class: className,
  badge,
  title,
  description,
  image,
  price,
  locale,
  discountLabel,
  note,
  buttons,
  ...props
} = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="grid gap-8 lg:grid-cols-2 lg:items-center">
    <Image
      src={image.src}
      alt={image.alt}
      class="aspect-[16/11] w-full rounded-lg object-cover"
      widths={[640, 960, 1280]}
      sizes="(min-width: 80rem) 608px, (min-width: 64rem) 50vw, 100vw"
      loading="eager"
      fetchpriority="high"
    />
    <div class="flex flex-col gap-5">
      <Badge variant="secondary" class="w-fit">
        {badge}
      </Badge>
      <h1 class="text-4xl font-semibold tracking-tight text-balance sm:text-5xl">
        {title}
      </h1>
      <p class="text-muted-foreground text-lg leading-8">{description}</p>
      <Price>
        <PriceValue
          price={price.value}
          compareAt={price.compareAt}
          currency={price.currency}
          {locale}
          {discountLabel}
        />
        <PriceUnit>{price.unit}</PriceUnit>
      </Price>
      <p class="border-y py-4 text-sm leading-7">{note}</p>
      <div class="flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => <Button as="a" {href} variant={index === 0 ? 'default' : 'outline'}>
          {label}
        </Button>)}
      </div>
    </div>
  </SectionContainer>
</Section>

`````
