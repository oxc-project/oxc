# externals/fulldev-ui/components/blocks/cta-3.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -38,23 +38,22 @@
       </p>
     </div>
     <div class="flex flex-col gap-6 lg:items-end">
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
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarGroup, AvatarImage } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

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
}

const { class: className, title, description, buttons, socialProof, ...props } = Astro.props
---

<Section variant="floating" class={cn('bg-accent/50 shadow-none', className)} {...props}>
  <SectionContainer class="grid gap-8 lg:grid-cols-[minmax(0,1fr)_auto] lg:items-center">
    <div class="flex flex-col gap-5">
      <SectionTitle class="leading-[1.1]">{title}</SectionTitle>
      <p class="text-muted-foreground max-w-2xl text-lg leading-relaxed">
        {description}
      </p>
    </div>
    <div class="flex flex-col gap-6 lg:items-end">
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
  </SectionContainer>
</Section>

`````

### Expected (prettier)

`````astro
---
import type { ImageMetadata } from 'astro'
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarGroup, AvatarImage } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Rating } from '@/components/ui/rating'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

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
}

const { class: className, title, description, buttons, socialProof, ...props } = Astro.props
---

<Section variant="floating" class={cn('bg-accent/50 shadow-none', className)} {...props}>
  <SectionContainer class="grid gap-8 lg:grid-cols-[minmax(0,1fr)_auto] lg:items-center">
    <div class="flex flex-col gap-5">
      <SectionTitle class="leading-[1.1]">{title}</SectionTitle>
      <p class="text-muted-foreground max-w-2xl text-lg leading-relaxed">
        {description}
      </p>
    </div>
    <div class="flex flex-col gap-6 lg:items-end">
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
  </SectionContainer>
</Section>

`````
