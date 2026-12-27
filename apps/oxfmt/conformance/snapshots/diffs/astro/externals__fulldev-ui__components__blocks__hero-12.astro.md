# externals/fulldev-ui/components/blocks/hero-12.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -32,11 +32,13 @@
       <p class="text-muted-foreground max-w-md text-base leading-relaxed text-balance">
         {description}
       </p>
       <div class="flex flex-wrap gap-3">
-        {buttons.map(({ href, label }, index) => <Button as="a" {href} variant={index === 0 ? 'default' : 'secondary'}>
-          {label}
-        </Button>)}
+        {buttons.map(({ href, label }, index) => (
+          <Button as="a" {href} variant={index === 0 ? 'default' : 'secondary'}>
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
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  buttons: {
    label: string
    href: string
  }[]
  image: {
    src: ImageMetadata
    alt: string
  }
}

const { class: className, title, description, buttons, image, ...props } = Astro.props
---

<Section class={cn('gap-8 pt-8', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8 border-y py-8">
    <div class="flex flex-col gap-6 lg:flex-row lg:items-end lg:justify-between">
      <h1 class="text-foreground max-w-xl text-2xl leading-[1.2] font-semibold tracking-tight text-balance sm:text-3xl">
        {title}
      </h1>
      <p class="text-muted-foreground max-w-md text-base leading-relaxed text-balance">
        {description}
      </p>
      <div class="flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => (
          <Button as="a" {href} variant={index === 0 ? 'default' : 'secondary'}>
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
      loading="eager"
      fetchpriority="high"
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
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  buttons: {
    label: string
    href: string
  }[]
  image: {
    src: ImageMetadata
    alt: string
  }
}

const { class: className, title, description, buttons, image, ...props } = Astro.props
---

<Section class={cn('gap-8 pt-8', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8 border-y py-8">
    <div class="flex flex-col gap-6 lg:flex-row lg:items-end lg:justify-between">
      <h1 class="text-foreground max-w-xl text-2xl leading-[1.2] font-semibold tracking-tight text-balance sm:text-3xl">
        {title}
      </h1>
      <p class="text-muted-foreground max-w-md text-base leading-relaxed text-balance">
        {description}
      </p>
      <div class="flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => <Button as="a" {href} variant={index === 0 ? 'default' : 'secondary'}>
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
      loading="eager"
      fetchpriority="high"
    />
  </SectionContainer>
</Section>

`````
