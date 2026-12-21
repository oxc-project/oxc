# externals/fulldev-ui/components/blocks/cta-2.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -52,23 +52,22 @@
           {description}
         </p>
       </div>
       <div class="flex flex-wrap gap-3">
-        {buttons.map(({ href, label }, index) => <Button
-          as="a"
-          {href}
-          size="lg"
-          variant={index === 0 ? 'default' : 'outline'}
-        >
-          {label}
-        </Button>)}
+        {buttons.map(({ href, label }, index) => (
+          <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'outline'}>
+            {label}
+          </Button>
+        ))}
       </div>
       <div class="flex items-center gap-3">
         <AvatarGroup aria-hidden="true">
-          {socialProof.avatars.map((avatar) => <Avatar class="ring-background size-10 ring">
-            <AvatarImage src={avatar.image} />
-            <AvatarFallback>{avatar.initials}</AvatarFallback>
-          </Avatar>)}
+          {socialProof.avatars.map((avatar) => (
+            <Avatar class="ring-background size-10 ring">
+              <AvatarImage src={avatar.image} />
+              <AvatarFallback>{avatar.initials}</AvatarFallback>
+            </Avatar>
+          ))}
         </AvatarGroup>
         <div class="flex flex-col gap-0.5">
           <Rating value={socialProof.rating} aria-label={socialProof.ratingLabel} />
           <span class="text-muted-foreground text-xs">{socialProof.text}</span>

`````

### Actual (oxfmt)

`````astro
---
import type { ImageMetadata } from 'astro'
import { Image } from 'astro:assets'
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarGroup, AvatarImage } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'
import PlaceholderImage from '@/assets/placeholder.svg'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  buttons: {
    label: string
    href: string
  }[]
  socialProof: {
    avatars: {
      image?: ImageMetadata
      initials: string
    }[]
    rating: number
    ratingLabel: string
    text: string
  }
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
  socialProof,
  image = { src: PlaceholderImage, alt: '' },
  ...props
} = Astro.props
---

<Section variant="floating" class={cn('', className)} {...props}>
  <SectionContainer class="grid gap-12 lg:grid-cols-2 lg:items-center">
    <div class="flex flex-col gap-6">
      <div class="flex flex-col gap-4">
        <SectionTitle class="leading-[1.1]">{title}</SectionTitle>
        <p class="text-muted-foreground text-lg leading-relaxed">
          {description}
        </p>
      </div>
      <div class="flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => (
          <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'outline'}>
            {label}
          </Button>
        ))}
      </div>
      <div class="flex items-center gap-3">
        <AvatarGroup aria-hidden="true">
          {socialProof.avatars.map((avatar) => (
            <Avatar class="ring-background size-10 ring">
              <AvatarImage src={avatar.image} />
              <AvatarFallback>{avatar.initials}</AvatarFallback>
            </Avatar>
          ))}
        </AvatarGroup>
        <div class="flex flex-col gap-0.5">
          <Rating value={socialProof.rating} aria-label={socialProof.ratingLabel} />
          <span class="text-muted-foreground text-xs">{socialProof.text}</span>
        </div>
      </div>
    </div>
    <Image
      src={image.src}
      alt={image.alt}
      class="aspect-[4/3] w-full rounded-xl border object-cover"
      widths={[640, 960, 1280]}
      sizes="(min-width: 80rem) 600px, (min-width: 64rem) 50vw, 100vw"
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
import { Avatar, AvatarFallback, AvatarGroup, AvatarImage } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'
import PlaceholderImage from '@/assets/placeholder.svg'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  buttons: {
    label: string
    href: string
  }[]
  socialProof: {
    avatars: {
      image?: ImageMetadata
      initials: string
    }[]
    rating: number
    ratingLabel: string
    text: string
  }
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
  socialProof,
  image = { src: PlaceholderImage, alt: '' },
  ...props
} = Astro.props
---

<Section variant="floating" class={cn('', className)} {...props}>
  <SectionContainer class="grid gap-12 lg:grid-cols-2 lg:items-center">
    <div class="flex flex-col gap-6">
      <div class="flex flex-col gap-4">
        <SectionTitle class="leading-[1.1]">{title}</SectionTitle>
        <p class="text-muted-foreground text-lg leading-relaxed">
          {description}
        </p>
      </div>
      <div class="flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => <Button
          as="a"
          {href}
          size="lg"
          variant={index === 0 ? 'default' : 'outline'}
        >
          {label}
        </Button>)}
      </div>
      <div class="flex items-center gap-3">
        <AvatarGroup aria-hidden="true">
          {socialProof.avatars.map((avatar) => <Avatar class="ring-background size-10 ring">
            <AvatarImage src={avatar.image} />
            <AvatarFallback>{avatar.initials}</AvatarFallback>
          </Avatar>)}
        </AvatarGroup>
        <div class="flex flex-col gap-0.5">
          <Rating value={socialProof.rating} aria-label={socialProof.ratingLabel} />
          <span class="text-muted-foreground text-xs">{socialProof.text}</span>
        </div>
      </div>
    </div>
    <Image
      src={image.src}
      alt={image.alt}
      class="aspect-[4/3] w-full rounded-xl border object-cover"
      widths={[640, 960, 1280]}
      sizes="(min-width: 80rem) 600px, (min-width: 64rem) 50vw, 100vw"
    />
  </SectionContainer>
</Section>

`````
