# externals/fulldev-ui/components/blocks/services-2.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -40,30 +40,30 @@
         {description}
       </p>
     </div>
     <div class="grid gap-6 lg:gap-8">
-      {services.map((service) => <div
-        class="grid items-center gap-6 rounded-xl border p-4 shadow-xs md:grid-cols-[16rem_minmax(0,1fr)] md:p-0"
-      >
-        <Image
-          src={service.image?.src ?? PlaceholderImage}
-          alt={service.image?.alt ?? ''}
-          class="aspect-[4/3] w-full rounded-lg object-cover md:aspect-auto md:h-full md:rounded-l-xl md:rounded-r-none"
-          widths={[320, 480]}
-          sizes="(min-width: 768px) 16rem, 100vw"
-        />
-        <div class="flex flex-col gap-2 py-2 md:py-6 md:pr-6">
-          <span class="text-primary text-xs font-medium tracking-wider uppercase">
-            {service.label}
-          </span>
-          <h3 class="text-lg font-medium">{service.title}</h3>
-          <p class="text-muted-foreground text-sm leading-relaxed">
-            {service.description}
-          </p>
-          <Button as="a" href={service.button.href} variant="secondary" class="mt-1 w-fit">
-            {service.button.label}
-          </Button>
+      {services.map((service) => (
+        <div class="grid items-center gap-6 rounded-xl border p-4 shadow-xs md:grid-cols-[16rem_minmax(0,1fr)] md:p-0">
+          <Image
+            src={service.image?.src ?? PlaceholderImage}
+            alt={service.image?.alt ?? ''}
+            class="aspect-[4/3] w-full rounded-lg object-cover md:aspect-auto md:h-full md:rounded-l-xl md:rounded-r-none"
+            widths={[320, 480]}
+            sizes="(min-width: 768px) 16rem, 100vw"
+          />
+          <div class="flex flex-col gap-2 py-2 md:py-6 md:pr-6">
+            <span class="text-primary text-xs font-medium tracking-wider uppercase">
+              {service.label}
+            </span>
+            <h3 class="text-lg font-medium">{service.title}</h3>
+            <p class="text-muted-foreground text-sm leading-relaxed">
+              {service.description}
+            </p>
+            <Button as="a" href={service.button.href} variant="secondary" class="mt-1 w-fit">
+              {service.button.label}
+            </Button>
+          </div>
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

import { cn } from '@/lib/utils'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'
import PlaceholderImage from '@/assets/placeholder.svg'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  description: string
  services: {
    image?: {
      src: ImageMetadata
      alt: string
    }
    label: string
    title: string
    description: string
    button: {
      label: string
      href: string
    }
  }[]
}

const { class: className, badge, title, description, services, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-12">
    <div class="mx-auto max-w-2xl text-center">
      <Badge variant="secondary">{badge}</Badge>
      <SectionTitle class="mt-4">{title}</SectionTitle>
      <p class="text-muted-foreground mt-4 text-base leading-relaxed text-balance">
        {description}
      </p>
    </div>
    <div class="grid gap-6 lg:gap-8">
      {services.map((service) => (
        <div class="grid items-center gap-6 rounded-xl border p-4 shadow-xs md:grid-cols-[16rem_minmax(0,1fr)] md:p-0">
          <Image
            src={service.image?.src ?? PlaceholderImage}
            alt={service.image?.alt ?? ''}
            class="aspect-[4/3] w-full rounded-lg object-cover md:aspect-auto md:h-full md:rounded-l-xl md:rounded-r-none"
            widths={[320, 480]}
            sizes="(min-width: 768px) 16rem, 100vw"
          />
          <div class="flex flex-col gap-2 py-2 md:py-6 md:pr-6">
            <span class="text-primary text-xs font-medium tracking-wider uppercase">
              {service.label}
            </span>
            <h3 class="text-lg font-medium">{service.title}</h3>
            <p class="text-muted-foreground text-sm leading-relaxed">
              {service.description}
            </p>
            <Button as="a" href={service.button.href} variant="secondary" class="mt-1 w-fit">
              {service.button.label}
            </Button>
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

import { cn } from '@/lib/utils'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'
import PlaceholderImage from '@/assets/placeholder.svg'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  description: string
  services: {
    image?: {
      src: ImageMetadata
      alt: string
    }
    label: string
    title: string
    description: string
    button: {
      label: string
      href: string
    }
  }[]
}

const { class: className, badge, title, description, services, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-12">
    <div class="mx-auto max-w-2xl text-center">
      <Badge variant="secondary">{badge}</Badge>
      <SectionTitle class="mt-4">{title}</SectionTitle>
      <p class="text-muted-foreground mt-4 text-base leading-relaxed text-balance">
        {description}
      </p>
    </div>
    <div class="grid gap-6 lg:gap-8">
      {services.map((service) => <div
        class="grid items-center gap-6 rounded-xl border p-4 shadow-xs md:grid-cols-[16rem_minmax(0,1fr)] md:p-0"
      >
        <Image
          src={service.image?.src ?? PlaceholderImage}
          alt={service.image?.alt ?? ''}
          class="aspect-[4/3] w-full rounded-lg object-cover md:aspect-auto md:h-full md:rounded-l-xl md:rounded-r-none"
          widths={[320, 480]}
          sizes="(min-width: 768px) 16rem, 100vw"
        />
        <div class="flex flex-col gap-2 py-2 md:py-6 md:pr-6">
          <span class="text-primary text-xs font-medium tracking-wider uppercase">
            {service.label}
          </span>
          <h3 class="text-lg font-medium">{service.title}</h3>
          <p class="text-muted-foreground text-sm leading-relaxed">
            {service.description}
          </p>
          <Button as="a" href={service.button.href} variant="secondary" class="mt-1 w-fit">
            {service.button.label}
          </Button>
        </div>
      </div>)}
    </div>
  </SectionContainer>
</Section>

`````
