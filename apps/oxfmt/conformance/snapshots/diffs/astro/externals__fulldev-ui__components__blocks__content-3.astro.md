# externals/fulldev-ui/components/blocks/content-3.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -38,16 +38,13 @@
         <SectionTitle>{title}</SectionTitle>
         <SectionDescription class="mt-4">{description}</SectionDescription>
       </div>
       <div class="flex flex-wrap gap-3">
-        {buttons.map(({ href, label }, index) => <Button
-          as="a"
-          {href}
-          size="lg"
-          variant={index === 0 ? 'default' : 'secondary'}
-        >
-          {label}
-        </Button>)}
+        {buttons.map(({ href, label }, index) => (
+          <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'secondary'}>
+            {label}
+          </Button>
+        ))}
       </div>
     </div>
   </SectionContainer>
   <SectionContainer>

`````

### Actual (oxfmt)

`````astro
---
import type { ImageMetadata } from 'astro'
import { Image } from 'astro:assets'
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'
import PlaceholderImage from '@/assets/placeholder.svg'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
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
  buttons,
  image = { src: PlaceholderImage, alt: '' },
  ...props
} = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
      <div class="max-w-2xl">
        <SectionTitle>{title}</SectionTitle>
        <SectionDescription class="mt-4">{description}</SectionDescription>
      </div>
      <div class="flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => (
          <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'secondary'}>
            {label}
          </Button>
        ))}
      </div>
    </div>
  </SectionContainer>
  <SectionContainer>
    <Image
      src={image.src}
      alt={image.alt}
      class="aspect-video w-full rounded-xl border object-cover"
      widths={[640, 960, 1280, 1536]}
      sizes="(min-width: 80rem) 80rem, 100vw"
    />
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
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'
import PlaceholderImage from '@/assets/placeholder.svg'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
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
  buttons,
  image = { src: PlaceholderImage, alt: '' },
  ...props
} = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
      <div class="max-w-2xl">
        <SectionTitle>{title}</SectionTitle>
        <SectionDescription class="mt-4">{description}</SectionDescription>
      </div>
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
  </SectionContainer>
  <SectionContainer>
    <Image
      src={image.src}
      alt={image.alt}
      class="aspect-video w-full rounded-xl border object-cover"
      widths={[640, 960, 1280, 1536]}
      sizes="(min-width: 80rem) 80rem, 100vw"
    />
  </SectionContainer>
</Section>

`````
