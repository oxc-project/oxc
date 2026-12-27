# externals/fulldev-ui/components/blocks/cta-4.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -55,23 +55,22 @@
       <SectionTitle class="leading-[1.1]">{title}</SectionTitle>
       <SectionDescription>{description}</SectionDescription>
     </div>
     <div class="flex flex-wrap justify-center gap-3">
-      {buttons.map(({ href, label }, index) => <Button
-        as="a"
-        {href}
-        size="lg"
-        variant={index === 0 ? 'default' : 'outline'}
-      >
-        {label}
-      </Button>)}
+      {buttons.map(({ href, label }, index) => (
+        <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'outline'}>
+          {label}
+        </Button>
+      ))}
     </div>
     <div class="flex items-center gap-3">
       <AvatarGroup aria-hidden="true">
-        {socialProof.avatars.map((avatar) => <Avatar class="ring-background size-11 ring">
-          <AvatarImage src={avatar.image} />
-          <AvatarFallback>{avatar.initials}</AvatarFallback>
-        </Avatar>)}
+        {socialProof.avatars.map((avatar) => (
+          <Avatar class="ring-background size-11 ring">
+            <AvatarImage src={avatar.image} />
+            <AvatarFallback>{avatar.initials}</AvatarFallback>
+          </Avatar>
+        ))}
       </AvatarGroup>
       <div class="flex flex-col gap-0.5">
         <Rating value={socialProof.rating} aria-label={socialProof.ratingLabel} />
         <span class="text-muted-foreground text-sm">{socialProof.text}</span>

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
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'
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
  }
}

const {
  class: className,
  title,
  description,
  buttons,
  socialProof,
  image = { src: PlaceholderImage },
  ...props
} = Astro.props
---

<Section variant="floating" class={cn('dark bg-background text-foreground overflow-hidden', className)} {...props}>
  <Image
    src={image.src}
    alt=""
    class="absolute inset-0 size-full object-cover opacity-50"
    widths={[640, 960, 1280, 1536]}
    sizes="(min-width: 80rem) 80rem, 100vw"
  />
  <SectionContainer class="flex flex-col gap-8 items-center text-center">
    <div class="flex max-w-2xl flex-col items-center gap-5">
      <SectionTitle class="leading-[1.1]">{title}</SectionTitle>
      <SectionDescription>{description}</SectionDescription>
    </div>
    <div class="flex flex-wrap justify-center gap-3">
      {buttons.map(({ href, label }, index) => (
        <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'outline'}>
          {label}
        </Button>
      ))}
    </div>
    <div class="flex items-center gap-3">
      <AvatarGroup aria-hidden="true">
        {socialProof.avatars.map((avatar) => (
          <Avatar class="ring-background size-11 ring">
            <AvatarImage src={avatar.image} />
            <AvatarFallback>{avatar.initials}</AvatarFallback>
          </Avatar>
        ))}
      </AvatarGroup>
      <div class="flex flex-col gap-0.5">
        <Rating value={socialProof.rating} aria-label={socialProof.ratingLabel} />
        <span class="text-muted-foreground text-sm">{socialProof.text}</span>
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
import { Avatar, AvatarFallback, AvatarGroup, AvatarImage } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'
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
  }
}

const {
  class: className,
  title,
  description,
  buttons,
  socialProof,
  image = { src: PlaceholderImage },
  ...props
} = Astro.props
---

<Section variant="floating" class={cn('dark bg-background text-foreground overflow-hidden', className)} {...props}>
  <Image
    src={image.src}
    alt=""
    class="absolute inset-0 size-full object-cover opacity-50"
    widths={[640, 960, 1280, 1536]}
    sizes="(min-width: 80rem) 80rem, 100vw"
  />
  <SectionContainer class="flex flex-col gap-8 items-center text-center">
    <div class="flex max-w-2xl flex-col items-center gap-5">
      <SectionTitle class="leading-[1.1]">{title}</SectionTitle>
      <SectionDescription>{description}</SectionDescription>
    </div>
    <div class="flex flex-wrap justify-center gap-3">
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
        {socialProof.avatars.map((avatar) => <Avatar class="ring-background size-11 ring">
          <AvatarImage src={avatar.image} />
          <AvatarFallback>{avatar.initials}</AvatarFallback>
        </Avatar>)}
      </AvatarGroup>
      <div class="flex flex-col gap-0.5">
        <Rating value={socialProof.rating} aria-label={socialProof.ratingLabel} />
        <span class="text-muted-foreground text-sm">{socialProof.text}</span>
      </div>
    </div>
  </SectionContainer>
</Section>

`````
