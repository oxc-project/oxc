# externals/fulldev-ui/components/blocks/hero-7.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -47,29 +47,30 @@
           {description}
         </p>
       </div>
       <ul class="flex flex-col gap-3">
-        {features.map((feature) => <li class="flex items-start gap-3 text-sm">
-          <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
-          {feature}
-        </li>)}
+        {features.map((feature) => (
+          <li class="flex items-start gap-3 text-sm">
+            <CheckIcon class="text-primary mt-0.5 size-4 shrink-0" />
+            {feature}
+          </li>
+        ))}
       </ul>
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
       <div class="flex items-center gap-3">
         <AvatarGroup aria-hidden="true">
-          {socialProof.avatars.map((avatar) => <Avatar class="ring-background size-11 ring">
-            <AvatarImage src={avatar.image} />
-            <AvatarFallback>{avatar.initials}</AvatarFallback>
-          </Avatar>)}
+          {socialProof.avatars.map((avatar) => (
+            <Avatar class="ring-background size-11 ring">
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
import { CheckIcon } from '@lucide/astro'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarGroup, AvatarImage } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  features: string[]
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

const { class: className, title, description, features, buttons, socialProof, image, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="grid gap-12 lg:grid-cols-[2fr_3fr] lg:items-center lg:gap-0">
    <div class="flex flex-col gap-6 lg:pr-12">
      <div class="flex flex-col gap-4">
        <h1 class="text-foreground text-4xl leading-[1.1] font-semibold tracking-tight text-balance sm:text-5xl">
          {title}
        </h1>
        <p class="text-muted-foreground text-lg leading-relaxed">
          {description}
        </p>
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
          <span class="text-muted-foreground text-xs">{socialProof.text}</span>
        </div>
      </div>
    </div>
    <Image
      src={image.src}
      alt={image.alt}
      class="aspect-[4/3] w-full rounded-xl border object-cover"
      widths={[640, 960, 1280]}
      sizes="(min-width: 80rem) 750px, (min-width: 64rem) 60vw, 100vw"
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
import { CheckIcon } from '@lucide/astro'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarGroup, AvatarImage } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  features: string[]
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

const { class: className, title, description, features, buttons, socialProof, image, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="grid gap-12 lg:grid-cols-[2fr_3fr] lg:items-center lg:gap-0">
    <div class="flex flex-col gap-6 lg:pr-12">
      <div class="flex flex-col gap-4">
        <h1 class="text-foreground text-4xl leading-[1.1] font-semibold tracking-tight text-balance sm:text-5xl">
          {title}
        </h1>
        <p class="text-muted-foreground text-lg leading-relaxed">
          {description}
        </p>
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
      <div class="flex items-center gap-3">
        <AvatarGroup aria-hidden="true">
          {socialProof.avatars.map((avatar) => <Avatar class="ring-background size-11 ring">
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
      sizes="(min-width: 80rem) 750px, (min-width: 64rem) 60vw, 100vw"
      loading="eager"
      fetchpriority="high"
    />
  </SectionContainer>
</Section>

`````
