# externals/fulldev-ui/components/blocks/hero-1.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -29,26 +29,25 @@
 ---
 
 <Section class={cn('', className)} {...props}>
   <SectionContainer class="flex flex-col items-center gap-8 text-center">
-    {badge && <Badge as="a" href={badge.href} variant="secondary">
-      {badge.label}
-    </Badge>}
+    {badge && (
+      <Badge as="a" href={badge.href} variant="secondary">
+        {badge.label}
+      </Badge>
+    )}
     <h1
       class="text-foreground max-w-4xl text-4xl leading-[1.1] font-semibold tracking-tight text-balance sm:text-5xl lg:text-6xl"
     >
       {title}
     </h1>
     <SectionDescription class="max-w-2xl">{description}</SectionDescription>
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
   <SectionContainer>
     <Image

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
import { Section, SectionContainer, SectionDescription } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  badge?: {
    label: string
    href: string
  }
  buttons: {
    label: string
    href: string
  }[]
  image: {
    src: ImageMetadata
    alt: string
  }
}

const { class: className, title, description, badge, buttons, image, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-8 text-center">
    {badge && (
      <Badge as="a" href={badge.href} variant="secondary">
        {badge.label}
      </Badge>
    )}
    <h1
      class="text-foreground max-w-4xl text-4xl leading-[1.1] font-semibold tracking-tight text-balance sm:text-5xl lg:text-6xl"
    >
      {title}
    </h1>
    <SectionDescription class="max-w-2xl">{description}</SectionDescription>
    <div class="flex flex-wrap justify-center gap-3">
      {buttons.map(({ href, label }, index) => (
        <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'secondary'}>
          {label}
        </Button>
      ))}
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
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionDescription } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  badge?: {
    label: string
    href: string
  }
  buttons: {
    label: string
    href: string
  }[]
  image: {
    src: ImageMetadata
    alt: string
  }
}

const { class: className, title, description, badge, buttons, image, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-8 text-center">
    {badge && <Badge as="a" href={badge.href} variant="secondary">
      {badge.label}
    </Badge>}
    <h1
      class="text-foreground max-w-4xl text-4xl leading-[1.1] font-semibold tracking-tight text-balance sm:text-5xl lg:text-6xl"
    >
      {title}
    </h1>
    <SectionDescription class="max-w-2xl">{description}</SectionDescription>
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
