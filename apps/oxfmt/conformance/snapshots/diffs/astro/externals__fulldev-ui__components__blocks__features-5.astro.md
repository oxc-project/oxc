# externals/fulldev-ui/components/blocks/features-5.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -26,20 +26,22 @@
     </div>
   </SectionContainer>
   <SectionContainer>
     <ul class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
-      {features.map((feature) => <li class="flex flex-col items-center gap-4 text-center">
-        <div
-          class="bg-primary/5 text-primary border-primary/20 flex size-12 items-center justify-center rounded-xl border"
-        >
-          <Icon name={feature.icon} class="size-5" />
-        </div>
-        <h3 class="text-foreground text-base font-medium text-balance">
-          {feature.title}
-        </h3>
-        <p class="text-muted-foreground text-sm leading-relaxed text-balance">
-          {feature.description}
-        </p>
-      </li>)}
+      {features.map((feature) => (
+        <li class="flex flex-col items-center gap-4 text-center">
+          <div
+            class="bg-primary/5 text-primary border-primary/20 flex size-12 items-center justify-center rounded-xl border"
+          >
+            <Icon name={feature.icon} class="size-5" />
+          </div>
+          <h3 class="text-foreground text-base font-medium text-balance">
+            {feature.title}
+          </h3>
+          <p class="text-muted-foreground text-sm leading-relaxed text-balance">
+            {feature.description}
+          </p>
+        </li>
+      ))}
     </ul>
   </SectionContainer>
 </Section>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Icon } from '@/components/ui/icon'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  features: {
    title: string
    description: string
    icon: string
  }[]
}

const { class: className, title, description, features, ...props } = Astro.props
---

<Section variant="floating" class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-6 text-center">
    <div class="flex max-w-2xl flex-col items-center gap-4">
      <SectionTitle>{title}</SectionTitle>
      <SectionDescription class="max-w-2xl">{description}</SectionDescription>
    </div>
  </SectionContainer>
  <SectionContainer>
    <ul class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
      {features.map((feature) => (
        <li class="flex flex-col items-center gap-4 text-center">
          <div
            class="bg-primary/5 text-primary border-primary/20 flex size-12 items-center justify-center rounded-xl border"
          >
            <Icon name={feature.icon} class="size-5" />
          </div>
          <h3 class="text-foreground text-base font-medium text-balance">
            {feature.title}
          </h3>
          <p class="text-muted-foreground text-sm leading-relaxed text-balance">
            {feature.description}
          </p>
        </li>
      ))}
    </ul>
  </SectionContainer>
</Section>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Icon } from '@/components/ui/icon'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  features: {
    title: string
    description: string
    icon: string
  }[]
}

const { class: className, title, description, features, ...props } = Astro.props
---

<Section variant="floating" class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-6 text-center">
    <div class="flex max-w-2xl flex-col items-center gap-4">
      <SectionTitle>{title}</SectionTitle>
      <SectionDescription class="max-w-2xl">{description}</SectionDescription>
    </div>
  </SectionContainer>
  <SectionContainer>
    <ul class="grid gap-6 sm:grid-cols-2 lg:grid-cols-3">
      {features.map((feature) => <li class="flex flex-col items-center gap-4 text-center">
        <div
          class="bg-primary/5 text-primary border-primary/20 flex size-12 items-center justify-center rounded-xl border"
        >
          <Icon name={feature.icon} class="size-5" />
        </div>
        <h3 class="text-foreground text-base font-medium text-balance">
          {feature.title}
        </h3>
        <p class="text-muted-foreground text-sm leading-relaxed text-balance">
          {feature.description}
        </p>
      </li>)}
    </ul>
  </SectionContainer>
</Section>

`````
