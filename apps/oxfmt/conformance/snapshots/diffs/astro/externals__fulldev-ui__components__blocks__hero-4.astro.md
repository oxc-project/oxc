# externals/fulldev-ui/components/blocks/hero-4.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -34,22 +34,21 @@
     <p class="text-foreground/80 max-w-2xl text-lg leading-relaxed text-balance">
       {description}
     </p>
     <ul class="flex flex-wrap justify-center gap-x-6 gap-y-2">
-      {features.map((feature) => <li class="flex items-start gap-2 text-sm">
-        <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
-        {feature}
-      </li>)}
+      {features.map((feature) => (
+        <li class="flex items-start gap-2 text-sm">
+          <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
+          {feature}
+        </li>
+      ))}
     </ul>
     <div class="flex flex-wrap justify-center gap-3">
-      {buttons.map(({ href, label }, index) => <Button
-        as="a"
-        {href}
-        size="lg"
-        variant={index === 0 ? 'default' : 'secondary'}
-      >
-        {label}
-      </Button>)}
+      {buttons.map(({ href, label }, index) => (
+        <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'secondary'}>
+          {label}
+        </Button>
+      ))}
     </div>
   </SectionContainer>
   <div class="bg-background pointer-events-none absolute inset-0">
     <Image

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
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  features: string[]
  buttons: {
    label: string
    href: string
  }[]
  image: {
    src: ImageMetadata
  }
}

const { class: className, title, description, features, buttons, image, ...props } = Astro.props
---

<Section class={cn('dark bg-background text-foreground min-h-screen justify-center', className)} {...props}>
  <SectionContainer class="flex flex-col relative z-10 items-center gap-8 text-center">
    <h1
      class="text-foreground max-w-4xl text-4xl leading-[1.1] font-semibold tracking-tight text-balance sm:text-5xl lg:text-6xl"
    >
      {title}
    </h1>
    <p class="text-foreground/80 max-w-2xl text-lg leading-relaxed text-balance">
      {description}
    </p>
    <ul class="flex flex-wrap justify-center gap-x-6 gap-y-2">
      {features.map((feature) => (
        <li class="flex items-start gap-2 text-sm">
          <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
          {feature}
        </li>
      ))}
    </ul>
    <div class="flex flex-wrap justify-center gap-3">
      {buttons.map(({ href, label }, index) => (
        <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'secondary'}>
          {label}
        </Button>
      ))}
    </div>
  </SectionContainer>
  <div class="bg-background pointer-events-none absolute inset-0">
    <Image
      src={image.src}
      alt=""
      class="size-full object-cover opacity-50"
      widths={[640, 960, 1280, 1920]}
      sizes="100vw"
      loading="eager"
      fetchpriority="high"
    />
  </div>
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
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  features: string[]
  buttons: {
    label: string
    href: string
  }[]
  image: {
    src: ImageMetadata
  }
}

const { class: className, title, description, features, buttons, image, ...props } = Astro.props
---

<Section class={cn('dark bg-background text-foreground min-h-screen justify-center', className)} {...props}>
  <SectionContainer class="flex flex-col relative z-10 items-center gap-8 text-center">
    <h1
      class="text-foreground max-w-4xl text-4xl leading-[1.1] font-semibold tracking-tight text-balance sm:text-5xl lg:text-6xl"
    >
      {title}
    </h1>
    <p class="text-foreground/80 max-w-2xl text-lg leading-relaxed text-balance">
      {description}
    </p>
    <ul class="flex flex-wrap justify-center gap-x-6 gap-y-2">
      {features.map((feature) => <li class="flex items-start gap-2 text-sm">
        <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
        {feature}
      </li>)}
    </ul>
    <div class="flex flex-wrap justify-center gap-3">
      {buttons.map(({ href, label }, index) => <Button
        as="a"
        {href}
        size="lg"
        variant={index === 0 ? 'default' : 'secondary'}
      >
        {label}
      </Button>)}
    </div>
  </SectionContainer>
  <div class="bg-background pointer-events-none absolute inset-0">
    <Image
      src={image.src}
      alt=""
      class="size-full object-cover opacity-50"
      widths={[640, 960, 1280, 1920]}
      sizes="100vw"
      loading="eager"
      fetchpriority="high"
    />
  </div>
</Section>

`````
