# externals/fulldev-ui/components/blocks/services-5.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -36,25 +36,29 @@
     </div>
     <div
       class="ring-foreground/10 bg-border grid gap-px overflow-hidden rounded-xl ring-1 ring-inset sm:grid-cols-2 lg:grid-cols-4"
     >
-      {services.map((service) => <div class="bg-background relative flex flex-col gap-4 p-7">
-        <div
-          class="bg-primary/10 text-primary ring-primary/15 flex size-10 items-center justify-center rounded-lg ring-1 ring-inset"
-        >
-          <Icon name={service.icon} class="size-5" />
+      {services.map((service) => (
+        <div class="bg-background relative flex flex-col gap-4 p-7">
+          <div
+            class="bg-primary/10 text-primary ring-primary/15 flex size-10 items-center justify-center rounded-lg ring-1 ring-inset"
+          >
+            <Icon name={service.icon} class="size-5" />
+          </div>
+          <h3 class="text-base font-medium tracking-tight">{service.title}</h3>
+          <p class="text-muted-foreground text-sm leading-relaxed">
+            {service.description}
+          </p>
+          {service.link && (
+            <a
+              href={service.link.href}
+              class="text-primary mt-auto inline-flex w-fit items-center gap-1.5 text-sm font-medium underline-offset-4 hover:underline"
+            >
+              {service.link.label}
+              <ArrowRightIcon class="size-3.5" />
+            </a>
+          )}
         </div>
-        <h3 class="text-base font-medium tracking-tight">{service.title}</h3>
-        <p class="text-muted-foreground text-sm leading-relaxed">
-          {service.description}
-        </p>
-        {service.link && <a
-          href={service.link.href}
-          class="text-primary mt-auto inline-flex w-fit items-center gap-1.5 text-sm font-medium underline-offset-4 hover:underline"
-        >
-          {service.link.label}
-          <ArrowRightIcon class="size-3.5" />
-        </a>}
-      </div>)}
+      ))}
     </div>
   </SectionContainer>
 </Section>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'
import ArrowRightIcon from '@lucide/astro/icons/arrow-right'

import { cn } from '@/lib/utils'
import { Badge } from '@/components/ui/badge'
import { Icon } from '@/components/ui/icon'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  description: string
  services: {
    icon: string
    title: string
    description: string
    link?: {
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
    <div
      class="ring-foreground/10 bg-border grid gap-px overflow-hidden rounded-xl ring-1 ring-inset sm:grid-cols-2 lg:grid-cols-4"
    >
      {services.map((service) => (
        <div class="bg-background relative flex flex-col gap-4 p-7">
          <div
            class="bg-primary/10 text-primary ring-primary/15 flex size-10 items-center justify-center rounded-lg ring-1 ring-inset"
          >
            <Icon name={service.icon} class="size-5" />
          </div>
          <h3 class="text-base font-medium tracking-tight">{service.title}</h3>
          <p class="text-muted-foreground text-sm leading-relaxed">
            {service.description}
          </p>
          {service.link && (
            <a
              href={service.link.href}
              class="text-primary mt-auto inline-flex w-fit items-center gap-1.5 text-sm font-medium underline-offset-4 hover:underline"
            >
              {service.link.label}
              <ArrowRightIcon class="size-3.5" />
            </a>
          )}
        </div>
      ))}
    </div>
  </SectionContainer>
</Section>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'
import ArrowRightIcon from '@lucide/astro/icons/arrow-right'

import { cn } from '@/lib/utils'
import { Badge } from '@/components/ui/badge'
import { Icon } from '@/components/ui/icon'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  description: string
  services: {
    icon: string
    title: string
    description: string
    link?: {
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
    <div
      class="ring-foreground/10 bg-border grid gap-px overflow-hidden rounded-xl ring-1 ring-inset sm:grid-cols-2 lg:grid-cols-4"
    >
      {services.map((service) => <div class="bg-background relative flex flex-col gap-4 p-7">
        <div
          class="bg-primary/10 text-primary ring-primary/15 flex size-10 items-center justify-center rounded-lg ring-1 ring-inset"
        >
          <Icon name={service.icon} class="size-5" />
        </div>
        <h3 class="text-base font-medium tracking-tight">{service.title}</h3>
        <p class="text-muted-foreground text-sm leading-relaxed">
          {service.description}
        </p>
        {service.link && <a
          href={service.link.href}
          class="text-primary mt-auto inline-flex w-fit items-center gap-1.5 text-sm font-medium underline-offset-4 hover:underline"
        >
          {service.link.label}
          <ArrowRightIcon class="size-3.5" />
        </a>}
      </div>)}
    </div>
  </SectionContainer>
</Section>

`````
