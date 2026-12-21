# externals/fulldev-ui/components/blocks/hero-2.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -37,12 +37,14 @@
 <Section class={cn('', className)} {...props}>
   <SectionContainer class="flex flex-col items-center gap-8 text-center">
     <div class="flex flex-col items-center gap-3">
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
       <div class="flex items-center gap-2">
         <Rating value={socialProof.rating} aria-label={socialProof.ratingLabel} />
         <span class="text-muted-foreground text-sm">{socialProof.text}</span>
@@ -54,16 +56,13 @@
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
import { Avatar, AvatarFallback, AvatarGroup, AvatarImage } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionDescription } from '@/components/ui/section'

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
  image: {
    src: ImageMetadata
    alt: string
  }
}

const { class: className, title, description, buttons, socialProof, image, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-8 text-center">
    <div class="flex flex-col items-center gap-3">
      <AvatarGroup aria-hidden="true">
        {socialProof.avatars.map((avatar) => (
          <Avatar class="ring-background size-11 ring">
            <AvatarImage src={avatar.image} />
            <AvatarFallback>{avatar.initials}</AvatarFallback>
          </Avatar>
        ))}
      </AvatarGroup>
      <div class="flex items-center gap-2">
        <Rating value={socialProof.rating} aria-label={socialProof.ratingLabel} />
        <span class="text-muted-foreground text-sm">{socialProof.text}</span>
      </div>
    </div>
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
import { Avatar, AvatarFallback, AvatarGroup, AvatarImage } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionDescription } from '@/components/ui/section'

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
  image: {
    src: ImageMetadata
    alt: string
  }
}

const { class: className, title, description, buttons, socialProof, image, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-8 text-center">
    <div class="flex flex-col items-center gap-3">
      <AvatarGroup aria-hidden="true">
        {socialProof.avatars.map((avatar) => <Avatar class="ring-background size-11 ring">
          <AvatarImage src={avatar.image} />
          <AvatarFallback>{avatar.initials}</AvatarFallback>
        </Avatar>)}
      </AvatarGroup>
      <div class="flex items-center gap-2">
        <Rating value={socialProof.rating} aria-label={socialProof.ratingLabel} />
        <span class="text-muted-foreground text-sm">{socialProof.text}</span>
      </div>
    </div>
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
