# externals/fulldev-ui/components/blocks/services-7.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -44,53 +44,62 @@
           {description}
         </p>
       </div>
       <div class="flex flex-wrap gap-3">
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
     <div class="grid gap-6 lg:grid-cols-3">
       {services.map((service, index) => {
         const Wrapper = service.href != null ? 'a' : 'div'
-        return <Wrapper
-          href={service.href}
-          class={cn(
-            'group/service flex flex-col overflow-hidden rounded-xl border shadow-xs',
-            service.href != null && 'transition-shadow hover:shadow-md',
-            index === 0 && 'lg:col-span-2 lg:row-span-2',
-          )}
-        >
-          <Image
-            src={service.image?.src ?? PlaceholderImage}
-            alt={service.image?.alt ?? ''}
-            class={cn('w-full object-cover', index === 0 ? 'aspect-[16/9]' : 'aspect-[16/10]')}
-            widths={[320, 480, 640, 960]}
-            sizes={
-              index === 0
-                ? '(min-width: 80rem) 824px, (min-width: 64rem) 66vw, 100vw'
-                : '(min-width: 80rem) 400px, (min-width: 64rem) 33vw, 100vw'
-            }
-          />
-          <div class="flex flex-1 flex-col gap-2 p-5">
-            <Badge variant="secondary" class="w-fit">
-              {service.label}
-            </Badge>
-            <h3 class={cn('font-medium', index === 0 ? 'text-xl' : 'text-base')}>
-              {service.title}
-            </h3>
-            <p class="text-muted-foreground text-sm leading-relaxed">
-              {service.description}
-            </p>
-            {service.href != null && <div
-              class={cn('text-primary flex items-center gap-1.5 pt-2 text-sm font-medium', index !== 0 && 'mt-auto')}
-            >
-              {linkLabel}
-              <ArrowRightIcon class="size-3.5 transition-transform group-hover/service:translate-x-1" />
-            </div>}
-          </div>
-        </Wrapper>
+        return (
+          <Wrapper
+            href={service.href}
+            class={cn(
+              'group/service flex flex-col overflow-hidden rounded-xl border shadow-xs',
+              service.href != null && 'transition-shadow hover:shadow-md',
+              index === 0 && 'lg:col-span-2 lg:row-span-2',
+            )}
+          >
+            <Image
+              src={service.image?.src ?? PlaceholderImage}
+              alt={service.image?.alt ?? ''}
+              class={cn('w-full object-cover', index === 0 ? 'aspect-[16/9]' : 'aspect-[16/10]')}
+              widths={[320, 480, 640, 960]}
+              sizes={
+                index === 0
+                  ? '(min-width: 80rem) 824px, (min-width: 64rem) 66vw, 100vw'
+                  : '(min-width: 80rem) 400px, (min-width: 64rem) 33vw, 100vw'
+              }
+            />
+            <div class="flex flex-1 flex-col gap-2 p-5">
+              <Badge variant="secondary" class="w-fit">
+                {service.label}
+              </Badge>
+              <h3 class={cn('font-medium', index === 0 ? 'text-xl' : 'text-base')}>
+                {service.title}
+              </h3>
+              <p class="text-muted-foreground text-sm leading-relaxed">
+                {service.description}
+              </p>
+              {service.href != null && (
+                <div
+                  class={cn(
+                    'text-primary flex items-center gap-1.5 pt-2 text-sm font-medium',
+                    index !== 0 && 'mt-auto',
+                  )}
+                >
+                  {linkLabel}
+                  <ArrowRightIcon class="size-3.5 transition-transform group-hover/service:translate-x-1" />
+                </div>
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
  description: string
  linkLabel: string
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

const { class: className, badge, title, description, buttons, linkLabel, services, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
      <div class="max-w-2xl">
        <Badge variant="secondary">{badge}</Badge>
        <SectionTitle class="mt-4">{title}</SectionTitle>
        <p class="text-muted-foreground mt-4 text-base leading-relaxed text-balance">
          {description}
        </p>
      </div>
      <div class="flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => (
          <Button as="a" {href} variant={index === 0 ? 'default' : 'outline'}>
            {label}
          </Button>
        ))}
      </div>
    </div>
    <div class="grid gap-6 lg:grid-cols-3">
      {services.map((service, index) => {
        const Wrapper = service.href != null ? 'a' : 'div'
        return (
          <Wrapper
            href={service.href}
            class={cn(
              'group/service flex flex-col overflow-hidden rounded-xl border shadow-xs',
              service.href != null && 'transition-shadow hover:shadow-md',
              index === 0 && 'lg:col-span-2 lg:row-span-2',
            )}
          >
            <Image
              src={service.image?.src ?? PlaceholderImage}
              alt={service.image?.alt ?? ''}
              class={cn('w-full object-cover', index === 0 ? 'aspect-[16/9]' : 'aspect-[16/10]')}
              widths={[320, 480, 640, 960]}
              sizes={
                index === 0
                  ? '(min-width: 80rem) 824px, (min-width: 64rem) 66vw, 100vw'
                  : '(min-width: 80rem) 400px, (min-width: 64rem) 33vw, 100vw'
              }
            />
            <div class="flex flex-1 flex-col gap-2 p-5">
              <Badge variant="secondary" class="w-fit">
                {service.label}
              </Badge>
              <h3 class={cn('font-medium', index === 0 ? 'text-xl' : 'text-base')}>
                {service.title}
              </h3>
              <p class="text-muted-foreground text-sm leading-relaxed">
                {service.description}
              </p>
              {service.href != null && (
                <div
                  class={cn(
                    'text-primary flex items-center gap-1.5 pt-2 text-sm font-medium',
                    index !== 0 && 'mt-auto',
                  )}
                >
                  {linkLabel}
                  <ArrowRightIcon class="size-3.5 transition-transform group-hover/service:translate-x-1" />
                </div>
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
  description: string
  linkLabel: string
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

const { class: className, badge, title, description, buttons, linkLabel, services, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8">
    <div class="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
      <div class="max-w-2xl">
        <Badge variant="secondary">{badge}</Badge>
        <SectionTitle class="mt-4">{title}</SectionTitle>
        <p class="text-muted-foreground mt-4 text-base leading-relaxed text-balance">
          {description}
        </p>
      </div>
      <div class="flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => <Button as="a" {href} variant={index === 0 ? 'default' : 'outline'}>
          {label}
        </Button>)}
      </div>
    </div>
    <div class="grid gap-6 lg:grid-cols-3">
      {services.map((service, index) => {
        const Wrapper = service.href != null ? 'a' : 'div'
        return <Wrapper
          href={service.href}
          class={cn(
            'group/service flex flex-col overflow-hidden rounded-xl border shadow-xs',
            service.href != null && 'transition-shadow hover:shadow-md',
            index === 0 && 'lg:col-span-2 lg:row-span-2',
          )}
        >
          <Image
            src={service.image?.src ?? PlaceholderImage}
            alt={service.image?.alt ?? ''}
            class={cn('w-full object-cover', index === 0 ? 'aspect-[16/9]' : 'aspect-[16/10]')}
            widths={[320, 480, 640, 960]}
            sizes={
              index === 0
                ? '(min-width: 80rem) 824px, (min-width: 64rem) 66vw, 100vw'
                : '(min-width: 80rem) 400px, (min-width: 64rem) 33vw, 100vw'
            }
          />
          <div class="flex flex-1 flex-col gap-2 p-5">
            <Badge variant="secondary" class="w-fit">
              {service.label}
            </Badge>
            <h3 class={cn('font-medium', index === 0 ? 'text-xl' : 'text-base')}>
              {service.title}
            </h3>
            <p class="text-muted-foreground text-sm leading-relaxed">
              {service.description}
            </p>
            {service.href != null && <div
              class={cn('text-primary flex items-center gap-1.5 pt-2 text-sm font-medium', index !== 0 && 'mt-auto')}
            >
              {linkLabel}
              <ArrowRightIcon class="size-3.5 transition-transform group-hover/service:translate-x-1" />
            </div>}
          </div>
        </Wrapper>
      })}
    </div>
  </SectionContainer>
</Section>

`````
