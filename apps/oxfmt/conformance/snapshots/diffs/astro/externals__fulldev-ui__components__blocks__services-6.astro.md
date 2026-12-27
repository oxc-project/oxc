# externals/fulldev-ui/components/blocks/services-6.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -42,40 +42,44 @@
       <p class="text-muted-foreground mt-4 text-sm leading-relaxed">
         {description}
       </p>
       <div class="mt-6 flex flex-wrap gap-3">
-        {buttons.map(({ href, label }, index) => <Button as="a" {href} variant={index === 0 ? 'default' : 'outline'}>
-          {label}
-        </Button>)}
+        {buttons.map(({ href, label }, index) => (
+          <Button as="a" {href} variant={index === 0 ? 'default' : 'outline'}>
+            {label}
+          </Button>
+        ))}
       </div>
     </div>
     <div class="grid gap-6 sm:grid-cols-2">
-      {services.map((service) => <div
-        class="relative isolate flex aspect-square flex-col justify-end overflow-hidden rounded-xl bg-black"
-      >
-        <Image
-          src={service.image?.src ?? PlaceholderImage}
-          alt={service.image?.alt ?? ''}
-          class="absolute inset-0 -z-10 size-full object-cover opacity-60"
-          widths={[320, 480, 640]}
-          sizes="(min-width: 80rem) 436px, (min-width: 64rem) 35vw, (min-width: 40rem) 50vw, 100vw"
-        />
-        <div class="absolute inset-0 -z-10 bg-gradient-to-t from-black/70 to-transparent" />
-        <div class="flex items-end justify-between gap-4 p-5 text-white">
-          <div class="flex flex-col gap-1">
-            <h3 class="text-lg font-semibold">{service.title}</h3>
-            <p class="text-sm leading-relaxed text-white/75">
-              {service.description}
-            </p>
+      {services.map((service) => (
+        <div class="relative isolate flex aspect-square flex-col justify-end overflow-hidden rounded-xl bg-black">
+          <Image
+            src={service.image?.src ?? PlaceholderImage}
+            alt={service.image?.alt ?? ''}
+            class="absolute inset-0 -z-10 size-full object-cover opacity-60"
+            widths={[320, 480, 640]}
+            sizes="(min-width: 80rem) 436px, (min-width: 64rem) 35vw, (min-width: 40rem) 50vw, 100vw"
+          />
+          <div class="absolute inset-0 -z-10 bg-gradient-to-t from-black/70 to-transparent" />
+          <div class="flex items-end justify-between gap-4 p-5 text-white">
+            <div class="flex flex-col gap-1">
+              <h3 class="text-lg font-semibold">{service.title}</h3>
+              <p class="text-sm leading-relaxed text-white/75">
+                {service.description}
+              </p>
+            </div>
+            {service.href != null && (
+              <a
+                href={service.href}
+                aria-label={service.title}
+                class="shrink-0 rounded-full bg-white/15 p-2 backdrop-blur-sm transition-colors hover:bg-white/25"
+              >
+                <ArrowRightIcon class="size-4 text-white" />
+              </a>
+            )}
           </div>
-          {service.href != null && <a
-            href={service.href}
-            aria-label={service.title}
-            class="shrink-0 rounded-full bg-white/15 p-2 backdrop-blur-sm transition-colors hover:bg-white/25"
-          >
-            <ArrowRightIcon class="size-4 text-white" />
-          </a>}
         </div>
-      </div>)}
+      ))}
     </div>
   </SectionContainer>
 </Section>

`````

### Actual (oxfmt)

`````astro
---
import type { ImageMetadata } from 'astro'
import { Image } from 'astro:assets'
import type { HTMLAttributes } from 'astro/types'
import ArrowRightIcon from '@lucide/astro/icons/arrow-right'

import { cn } from '@/lib/utils'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Section, SectionContainer } from '@/components/ui/section'
import PlaceholderImage from '@/assets/placeholder.svg'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  description: string
  buttons: {
    label: string
    href: string
  }[]
  services: {
    image?: {
      src: ImageMetadata
      alt: string
    }
    title: string
    description: string
    href?: string
  }[]
}

const { class: className, badge, title, description, buttons, services, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="grid gap-8 lg:grid-cols-[20rem_minmax(0,1fr)] lg:items-start">
    <div class="lg:sticky lg:top-28">
      <Badge variant="secondary">{badge}</Badge>
      <h2 class="mt-4 text-3xl font-semibold tracking-tight text-balance">
        {title}
      </h2>
      <p class="text-muted-foreground mt-4 text-sm leading-relaxed">
        {description}
      </p>
      <div class="mt-6 flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => (
          <Button as="a" {href} variant={index === 0 ? 'default' : 'outline'}>
            {label}
          </Button>
        ))}
      </div>
    </div>
    <div class="grid gap-6 sm:grid-cols-2">
      {services.map((service) => (
        <div class="relative isolate flex aspect-square flex-col justify-end overflow-hidden rounded-xl bg-black">
          <Image
            src={service.image?.src ?? PlaceholderImage}
            alt={service.image?.alt ?? ''}
            class="absolute inset-0 -z-10 size-full object-cover opacity-60"
            widths={[320, 480, 640]}
            sizes="(min-width: 80rem) 436px, (min-width: 64rem) 35vw, (min-width: 40rem) 50vw, 100vw"
          />
          <div class="absolute inset-0 -z-10 bg-gradient-to-t from-black/70 to-transparent" />
          <div class="flex items-end justify-between gap-4 p-5 text-white">
            <div class="flex flex-col gap-1">
              <h3 class="text-lg font-semibold">{service.title}</h3>
              <p class="text-sm leading-relaxed text-white/75">
                {service.description}
              </p>
            </div>
            {service.href != null && (
              <a
                href={service.href}
                aria-label={service.title}
                class="shrink-0 rounded-full bg-white/15 p-2 backdrop-blur-sm transition-colors hover:bg-white/25"
              >
                <ArrowRightIcon class="size-4 text-white" />
              </a>
            )}
          </div>
        </div>
      ))}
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
import ArrowRightIcon from '@lucide/astro/icons/arrow-right'

import { cn } from '@/lib/utils'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Section, SectionContainer } from '@/components/ui/section'
import PlaceholderImage from '@/assets/placeholder.svg'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  description: string
  buttons: {
    label: string
    href: string
  }[]
  services: {
    image?: {
      src: ImageMetadata
      alt: string
    }
    title: string
    description: string
    href?: string
  }[]
}

const { class: className, badge, title, description, buttons, services, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="grid gap-8 lg:grid-cols-[20rem_minmax(0,1fr)] lg:items-start">
    <div class="lg:sticky lg:top-28">
      <Badge variant="secondary">{badge}</Badge>
      <h2 class="mt-4 text-3xl font-semibold tracking-tight text-balance">
        {title}
      </h2>
      <p class="text-muted-foreground mt-4 text-sm leading-relaxed">
        {description}
      </p>
      <div class="mt-6 flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => <Button as="a" {href} variant={index === 0 ? 'default' : 'outline'}>
          {label}
        </Button>)}
      </div>
    </div>
    <div class="grid gap-6 sm:grid-cols-2">
      {services.map((service) => <div
        class="relative isolate flex aspect-square flex-col justify-end overflow-hidden rounded-xl bg-black"
      >
        <Image
          src={service.image?.src ?? PlaceholderImage}
          alt={service.image?.alt ?? ''}
          class="absolute inset-0 -z-10 size-full object-cover opacity-60"
          widths={[320, 480, 640]}
          sizes="(min-width: 80rem) 436px, (min-width: 64rem) 35vw, (min-width: 40rem) 50vw, 100vw"
        />
        <div class="absolute inset-0 -z-10 bg-gradient-to-t from-black/70 to-transparent" />
        <div class="flex items-end justify-between gap-4 p-5 text-white">
          <div class="flex flex-col gap-1">
            <h3 class="text-lg font-semibold">{service.title}</h3>
            <p class="text-sm leading-relaxed text-white/75">
              {service.description}
            </p>
          </div>
          {service.href != null && <a
            href={service.href}
            aria-label={service.title}
            class="shrink-0 rounded-full bg-white/15 p-2 backdrop-blur-sm transition-colors hover:bg-white/25"
          >
            <ArrowRightIcon class="size-4 text-white" />
          </a>}
        </div>
      </div>)}
    </div>
  </SectionContainer>
</Section>

`````
