# externals/fulldev-ui/components/blocks/hero-8.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -34,16 +34,13 @@
           {description}
         </p>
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
     <Image
       src={image.src}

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

<Section class={cn('', className)} {...props}>
  <SectionContainer class="grid gap-12 lg:grid-cols-[1fr_3fr] lg:items-center lg:gap-0">
    <div class="flex flex-col gap-6 lg:pr-12">
      <div class="flex flex-col gap-4">
        <h1 class="text-foreground text-4xl leading-[1.1] font-semibold tracking-tight text-balance sm:text-5xl">
          {title}
        </h1>
        <p class="text-muted-foreground text-lg leading-relaxed">
          {description}
        </p>
      </div>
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
      sizes="(min-width: 80rem) 936px, (min-width: 64rem) 75vw, 100vw"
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

<Section class={cn('', className)} {...props}>
  <SectionContainer class="grid gap-12 lg:grid-cols-[1fr_3fr] lg:items-center lg:gap-0">
    <div class="flex flex-col gap-6 lg:pr-12">
      <div class="flex flex-col gap-4">
        <h1 class="text-foreground text-4xl leading-[1.1] font-semibold tracking-tight text-balance sm:text-5xl">
          {title}
        </h1>
        <p class="text-muted-foreground text-lg leading-relaxed">
          {description}
        </p>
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
    <Image
      src={image.src}
      alt={image.alt}
      class="aspect-[4/3] w-full rounded-xl border object-cover"
      widths={[640, 960, 1280]}
      sizes="(min-width: 80rem) 936px, (min-width: 64rem) 75vw, 100vw"
      loading="eager"
      fetchpriority="high"
    />
  </SectionContainer>
</Section>

`````
