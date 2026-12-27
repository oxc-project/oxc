# externals/fulldev-ui/components/blocks/features-6.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -29,24 +29,28 @@
       <p class="text-muted-foreground text-base leading-relaxed text-balance">
         {description}
       </p>
       <div class="mt-2 flex flex-wrap gap-3">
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
   </SectionContainer>
   <SectionContainer>
     <ul class="grid gap-12 sm:grid-cols-2 lg:grid-cols-3">
-      {features.map((feature) => <li>
-        <Separator />
-        <div class="pt-6">
-          <h3 class="text-foreground text-lg font-medium">{feature.title}</h3>
-          <p class="text-muted-foreground mt-2 text-sm leading-relaxed">
-            {feature.description}
-          </p>
-        </div>
-      </li>)}
+      {features.map((feature) => (
+        <li>
+          <Separator />
+          <div class="pt-6">
+            <h3 class="text-foreground text-lg font-medium">{feature.title}</h3>
+            <p class="text-muted-foreground mt-2 text-sm leading-relaxed">
+              {feature.description}
+            </p>
+          </div>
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
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'
import { Separator } from '@/components/ui/separator'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  buttons: {
    label: string
    href: string
  }[]
  features: {
    title: string
    description: string
  }[]
}

const { class: className, title, description, buttons, features, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer>
    <div class="flex max-w-2xl flex-col gap-4">
      <SectionTitle>{title}</SectionTitle>
      <p class="text-muted-foreground text-base leading-relaxed text-balance">
        {description}
      </p>
      <div class="mt-2 flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => (
          <Button as="a" {href} variant={index === 0 ? 'default' : 'outline'}>
            {label}
          </Button>
        ))}
      </div>
    </div>
  </SectionContainer>
  <SectionContainer>
    <ul class="grid gap-12 sm:grid-cols-2 lg:grid-cols-3">
      {features.map((feature) => (
        <li>
          <Separator />
          <div class="pt-6">
            <h3 class="text-foreground text-lg font-medium">{feature.title}</h3>
            <p class="text-muted-foreground mt-2 text-sm leading-relaxed">
              {feature.description}
            </p>
          </div>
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
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'
import { Separator } from '@/components/ui/separator'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  buttons: {
    label: string
    href: string
  }[]
  features: {
    title: string
    description: string
  }[]
}

const { class: className, title, description, buttons, features, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer>
    <div class="flex max-w-2xl flex-col gap-4">
      <SectionTitle>{title}</SectionTitle>
      <p class="text-muted-foreground text-base leading-relaxed text-balance">
        {description}
      </p>
      <div class="mt-2 flex flex-wrap gap-3">
        {buttons.map(({ href, label }, index) => <Button as="a" {href} variant={index === 0 ? 'default' : 'outline'}>
          {label}
        </Button>)}
      </div>
    </div>
  </SectionContainer>
  <SectionContainer>
    <ul class="grid gap-12 sm:grid-cols-2 lg:grid-cols-3">
      {features.map((feature) => <li>
        <Separator />
        <div class="pt-6">
          <h3 class="text-foreground text-lg font-medium">{feature.title}</h3>
          <p class="text-muted-foreground mt-2 text-sm leading-relaxed">
            {feature.description}
          </p>
        </div>
      </li>)}
    </ul>
  </SectionContainer>
</Section>

`````
