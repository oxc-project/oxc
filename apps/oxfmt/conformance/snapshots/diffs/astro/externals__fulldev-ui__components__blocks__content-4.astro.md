# externals/fulldev-ui/components/blocks/content-4.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -42,22 +42,21 @@
           <SectionTitle>{title}</SectionTitle>
           <SectionDescription>{description}</SectionDescription>
         </div>
         <ul class="flex flex-col gap-3">
-          {features.map((feature) => <li class="flex items-start gap-3 text-sm">
-            <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
-            {feature}
-          </li>)}
+          {features.map((feature) => (
+            <li class="flex items-start gap-3 text-sm">
+              <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
+              {feature}
+            </li>
+          ))}
         </ul>
         <div class="flex flex-wrap gap-3">
-          {buttons.map(({ href, label }, index) => <Button
-            as="a"
-            {href}
-            size="lg"
-            variant={index === 0 ? 'default' : 'secondary'}
-          >
-            {label}
-          </Button>)}
+          {buttons.map(({ href, label }, index) => (
+            <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'secondary'}>
+              {label}
+            </Button>
+          ))}
         </div>
       </div>
       <Image
         src={image.src}

`````

### Actual (oxfmt)

`````astro
---
import type { ImageMetadata } from 'astro'
import { Image } from 'astro:assets'
import type { HTMLAttributes } from 'astro/types'
import { CheckIcon } from '@lucide/astro'

import { cn } from '@/lib/utils'
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'
import PlaceholderImage from '@/assets/placeholder.svg'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  features: string[]
  buttons: {
    label: string
    href: string
  }[]
  image?: {
    src: ImageMetadata
    alt: string
  }
}

const {
  class: className,
  title,
  description,
  features,
  buttons,
  image = { src: PlaceholderImage, alt: '' },
  ...props
} = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer>
    <div class="grid gap-12 lg:grid-cols-[1fr_2fr] lg:items-center">
      <div class="flex flex-col gap-6">
        <div class="flex flex-col gap-4">
          <SectionTitle>{title}</SectionTitle>
          <SectionDescription>{description}</SectionDescription>
        </div>
        <ul class="flex flex-col gap-3">
          {features.map((feature) => (
            <li class="flex items-start gap-3 text-sm">
              <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
              {feature}
            </li>
          ))}
        </ul>
        <div class="flex flex-wrap gap-3">
          {buttons.map(({ href, label }, index) => (
            <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'secondary'}>
              {label}
            </Button>
          ))}
        </div>
      </div>
      <Image
        src={image.src}
        alt={image.alt}
        class="aspect-[4/3] w-full rounded-xl border object-cover"
        widths={[640, 960, 1280]}
        sizes="(min-width: 80rem) 800px, (min-width: 64rem) 66vw, 100vw"
      />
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
import { CheckIcon } from '@lucide/astro'

import { cn } from '@/lib/utils'
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'
import PlaceholderImage from '@/assets/placeholder.svg'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  features: string[]
  buttons: {
    label: string
    href: string
  }[]
  image?: {
    src: ImageMetadata
    alt: string
  }
}

const {
  class: className,
  title,
  description,
  features,
  buttons,
  image = { src: PlaceholderImage, alt: '' },
  ...props
} = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer>
    <div class="grid gap-12 lg:grid-cols-[1fr_2fr] lg:items-center">
      <div class="flex flex-col gap-6">
        <div class="flex flex-col gap-4">
          <SectionTitle>{title}</SectionTitle>
          <SectionDescription>{description}</SectionDescription>
        </div>
        <ul class="flex flex-col gap-3">
          {features.map((feature) => <li class="flex items-start gap-3 text-sm">
            <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
            {feature}
          </li>)}
        </ul>
        <div class="flex flex-wrap gap-3">
          {buttons.map(({ href, label }, index) => <Button
            as="a"
            {href}
            size="lg"
            variant={index === 0 ? 'default' : 'secondary'}
          >
            {label}
          </Button>)}
        </div>
      </div>
      <Image
        src={image.src}
        alt={image.alt}
        class="aspect-[4/3] w-full rounded-xl border object-cover"
        widths={[640, 960, 1280]}
        sizes="(min-width: 80rem) 800px, (min-width: 64rem) 66vw, 100vw"
      />
    </div>
  </SectionContainer>
</Section>

`````
