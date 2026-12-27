# externals/fulldev-ui/components/blocks/services-1.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -39,45 +39,51 @@
         <Badge variant="secondary">{badge}</Badge>
         <SectionTitle class="mt-4">{title}</SectionTitle>
       </div>
       <div class="flex flex-wrap gap-3">
-        {buttons.map(({ href, label }) => <Button as="a" {href} variant="outline">
-          {label}
-        </Button>)}
+        {buttons.map(({ href, label }) => (
+          <Button as="a" {href} variant="outline">
+            {label}
+          </Button>
+        ))}
       </div>
     </div>
     <div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
       {services.map((service) => {
         const Wrapper = service.href != null ? 'a' : 'div'
-        return <Wrapper
-          href={service.href}
-          class={cn(
-            'group/service flex flex-col gap-4 overflow-hidden rounded-xl border shadow-xs',
-            service.href != null && 'transition-shadow hover:shadow-md',
-          )}
-        >
-          <Image
-            src={service.image?.src ?? PlaceholderImage}
-            alt={service.image?.alt ?? ''}
-            class="aspect-[4/3] w-full object-cover"
-            widths={[320, 480, 640]}
-            sizes="(min-width: 80rem) 294px, (min-width: 64rem) 25vw, (min-width: 40rem) 50vw, 100vw"
-          />
-          <div class="flex flex-1 flex-col gap-2 px-5 pb-5">
-            <span class="text-primary text-xs font-medium">
-              {service.label}
-            </span>
-            <h3 class="text-base font-medium">{service.title}</h3>
-            <p class="text-muted-foreground text-sm leading-relaxed">
-              {service.description}
-            </p>
-            {service.href != null && <span class="mt-auto pt-2">
-              <ArrowRightIcon
-                class="text-muted-foreground size-4 transition-transform group-hover/service:translate-x-1"
-              />
-            </span>}
-          </div>
-        </Wrapper>
+        return (
+          <Wrapper
+            href={service.href}
+            class={cn(
+              'group/service flex flex-col gap-4 overflow-hidden rounded-xl border shadow-xs',
+              service.href != null && 'transition-shadow hover:shadow-md',
+            )}
+          >
+            <Image
+              src={service.image?.src ?? PlaceholderImage}
+              alt={service.image?.alt ?? ''}
+              class="aspect-[4/3] w-full object-cover"
+              widths={[320, 480, 640]}
+              sizes="(min-width: 80rem) 294px, (min-width: 64rem) 25vw, (min-width: 40rem) 50vw, 100vw"
+            />
+            <div class="flex flex-1 flex-col gap-2 px-5 pb-5">
+              <span class="text-primary text-xs font-medium">
+                {service.label}
+              </span>
+              <h3 class="text-base font-medium">{service.title}</h3>
+              <p class="text-muted-foreground text-sm leading-relaxed">
+                {service.description}
+              </p>
+              {service.href != null && (
+                <span class="mt-auto pt-2">
+                  <ArrowRightIcon
+                    class="text-muted-foreground size-4 transition-transform group-hover/service:translate-x-1"
+                  />
+                </span>
+              )}
+            </div>
+          </Wrapper>
+        )
       })}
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
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'
import PlaceholderImage from '@/assets/placeholder.svg'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  buttons: {
    label: string
    href: string
  }[]
  services: {
    image?: {
      src: ImageMetadata
      alt: string
    }
    label: string
    title: string
    description: string
    href?: string
  }[]
}

const { class: className, badge, title, buttons, services, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
      <div class="max-w-2xl">
        <Badge variant="secondary">{badge}</Badge>
        <SectionTitle class="mt-4">{title}</SectionTitle>
      </div>
      <div class="flex flex-wrap gap-3">
        {buttons.map(({ href, label }) => (
          <Button as="a" {href} variant="outline">
            {label}
          </Button>
        ))}
      </div>
    </div>
    <div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
      {services.map((service) => {
        const Wrapper = service.href != null ? 'a' : 'div'
        return (
          <Wrapper
            href={service.href}
            class={cn(
              'group/service flex flex-col gap-4 overflow-hidden rounded-xl border shadow-xs',
              service.href != null && 'transition-shadow hover:shadow-md',
            )}
          >
            <Image
              src={service.image?.src ?? PlaceholderImage}
              alt={service.image?.alt ?? ''}
              class="aspect-[4/3] w-full object-cover"
              widths={[320, 480, 640]}
              sizes="(min-width: 80rem) 294px, (min-width: 64rem) 25vw, (min-width: 40rem) 50vw, 100vw"
            />
            <div class="flex flex-1 flex-col gap-2 px-5 pb-5">
              <span class="text-primary text-xs font-medium">
                {service.label}
              </span>
              <h3 class="text-base font-medium">{service.title}</h3>
              <p class="text-muted-foreground text-sm leading-relaxed">
                {service.description}
              </p>
              {service.href != null && (
                <span class="mt-auto pt-2">
                  <ArrowRightIcon
                    class="text-muted-foreground size-4 transition-transform group-hover/service:translate-x-1"
                  />
                </span>
              )}
            </div>
          </Wrapper>
        )
      })}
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
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'
import PlaceholderImage from '@/assets/placeholder.svg'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  buttons: {
    label: string
    href: string
  }[]
  services: {
    image?: {
      src: ImageMetadata
      alt: string
    }
    label: string
    title: string
    description: string
    href?: string
  }[]
}

const { class: className, badge, title, buttons, services, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
      <div class="max-w-2xl">
        <Badge variant="secondary">{badge}</Badge>
        <SectionTitle class="mt-4">{title}</SectionTitle>
      </div>
      <div class="flex flex-wrap gap-3">
        {buttons.map(({ href, label }) => <Button as="a" {href} variant="outline">
          {label}
        </Button>)}
      </div>
    </div>
    <div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-4">
      {services.map((service) => {
        const Wrapper = service.href != null ? 'a' : 'div'
        return <Wrapper
          href={service.href}
          class={cn(
            'group/service flex flex-col gap-4 overflow-hidden rounded-xl border shadow-xs',
            service.href != null && 'transition-shadow hover:shadow-md',
          )}
        >
          <Image
            src={service.image?.src ?? PlaceholderImage}
            alt={service.image?.alt ?? ''}
            class="aspect-[4/3] w-full object-cover"
            widths={[320, 480, 640]}
            sizes="(min-width: 80rem) 294px, (min-width: 64rem) 25vw, (min-width: 40rem) 50vw, 100vw"
          />
          <div class="flex flex-1 flex-col gap-2 px-5 pb-5">
            <span class="text-primary text-xs font-medium">
              {service.label}
            </span>
            <h3 class="text-base font-medium">{service.title}</h3>
            <p class="text-muted-foreground text-sm leading-relaxed">
              {service.description}
            </p>
            {service.href != null && <span class="mt-auto pt-2">
              <ArrowRightIcon
                class="text-muted-foreground size-4 transition-transform group-hover/service:translate-x-1"
              />
            </span>}
          </div>
        </Wrapper>
      })}
    </div>
  </SectionContainer>
</Section>

`````
