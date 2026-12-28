# externals/fulldev-ui/components/blocks/cta-7.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -35,28 +35,27 @@
         {description}
       </SectionDescription>
     </div>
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
     <div class="flex flex-col items-center gap-4">
       <AvatarGroup aria-hidden="true">
-        {socialProof.avatars.map((avatar) => <Avatar class="ring-primary/10 bg-background size-11 ring">
-          <AvatarImage src={avatar.image} />
-          <AvatarFallback>{avatar.initials}</AvatarFallback>
-        </Avatar>)}
-        {socialProof.count != null && <AvatarGroupCount
-          class="bg-background text-foreground ring-primary/10 size-11 ring"
-        >
-          {socialProof.count}
-        </AvatarGroupCount>}
+        {socialProof.avatars.map((avatar) => (
+          <Avatar class="ring-primary/10 bg-background size-11 ring">
+            <AvatarImage src={avatar.image} />
+            <AvatarFallback>{avatar.initials}</AvatarFallback>
+          </Avatar>
+        ))}
+        {socialProof.count != null && (
+          <AvatarGroupCount class="bg-background text-foreground ring-primary/10 size-11 ring">
+            {socialProof.count}
+          </AvatarGroupCount>
+        )}
       </AvatarGroup>
       <span class="text-foreground/80 text-sm leading-snug">
         {socialProof.text}
       </span>

`````

### Actual (oxfmt)

`````astro
---
import type { ImageMetadata } from 'astro'
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Avatar, AvatarFallback, AvatarGroup, AvatarGroupCount, AvatarImage } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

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
    count?: string | number
    text: string
  }
}

const { class: className, title, description, buttons, socialProof, ...props } = Astro.props
---

<Section class={cn('bg-primary/10 border-primary/15 border-y', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8 items-center text-center">
    <div class="flex max-w-2xl flex-col items-center gap-5">
      <SectionTitle class="leading-[1.1]">{title}</SectionTitle>
      <SectionDescription class="text-foreground/80">
        {description}
      </SectionDescription>
    </div>
    <div class="flex flex-wrap justify-center gap-3">
      {buttons.map(({ href, label }, index) => (
        <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'secondary'}>
          {label}
        </Button>
      ))}
    </div>
    <div class="flex flex-col items-center gap-4">
      <AvatarGroup aria-hidden="true">
        {socialProof.avatars.map((avatar) => (
          <Avatar class="ring-primary/10 bg-background size-11 ring">
            <AvatarImage src={avatar.image} />
            <AvatarFallback>{avatar.initials}</AvatarFallback>
          </Avatar>
        ))}
        {socialProof.count != null && (
          <AvatarGroupCount class="bg-background text-foreground ring-primary/10 size-11 ring">
            {socialProof.count}
          </AvatarGroupCount>
        )}
      </AvatarGroup>
      <span class="text-foreground/80 text-sm leading-snug">
        {socialProof.text}
      </span>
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
import { Avatar, AvatarFallback, AvatarGroup, AvatarGroupCount, AvatarImage } from '@/components/ui/avatar'
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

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
    count?: string | number
    text: string
  }
}

const { class: className, title, description, buttons, socialProof, ...props } = Astro.props
---

<Section class={cn('bg-primary/10 border-primary/15 border-y', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8 items-center text-center">
    <div class="flex max-w-2xl flex-col items-center gap-5">
      <SectionTitle class="leading-[1.1]">{title}</SectionTitle>
      <SectionDescription class="text-foreground/80">
        {description}
      </SectionDescription>
    </div>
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
    <div class="flex flex-col items-center gap-4">
      <AvatarGroup aria-hidden="true">
        {socialProof.avatars.map((avatar) => <Avatar class="ring-primary/10 bg-background size-11 ring">
          <AvatarImage src={avatar.image} />
          <AvatarFallback>{avatar.initials}</AvatarFallback>
        </Avatar>)}
        {socialProof.count != null && <AvatarGroupCount
          class="bg-background text-foreground ring-primary/10 size-11 ring"
        >
          {socialProof.count}
        </AvatarGroupCount>}
      </AvatarGroup>
      <span class="text-foreground/80 text-sm leading-snug">
        {socialProof.text}
      </span>
    </div>
  </SectionContainer>
</Section>

`````
