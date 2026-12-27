# externals/fulldev-ui/components/blocks/features-3.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -30,24 +30,26 @@
     </div>
   </SectionContainer>
   <SectionContainer>
     <ul class="grid gap-6 sm:grid-cols-2">
-      {features.map((feature) => <li class="flex items-center gap-5 rounded-xl border p-4">
-        <Image
-          src={feature.image.src}
-          alt={feature.image.alt}
-          class="size-20 shrink-0 rounded-lg object-cover"
-          widths={[160, 320]}
-          sizes="80px"
-        />
-        <div class="flex flex-col gap-1.5">
-          <h3 class="text-foreground text-base font-medium">
-            {feature.title}
-          </h3>
-          <p class="text-muted-foreground text-sm leading-relaxed">
-            {feature.description}
-          </p>
-        </div>
-      </li>)}
+      {features.map((feature) => (
+        <li class="flex items-center gap-5 rounded-xl border p-4">
+          <Image
+            src={feature.image.src}
+            alt={feature.image.alt}
+            class="size-20 shrink-0 rounded-lg object-cover"
+            widths={[160, 320]}
+            sizes="80px"
+          />
+          <div class="flex flex-col gap-1.5">
+            <h3 class="text-foreground text-base font-medium">
+              {feature.title}
+            </h3>
+            <p class="text-muted-foreground text-sm leading-relaxed">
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
import type { ImageMetadata } from 'astro'
import { Image } from 'astro:assets'
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  features: {
    title: string
    description: string
    image: {
      src: ImageMetadata
      alt: string
    }
  }[]
}

const { class: className, title, description, features, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-6 text-center">
    <div class="flex max-w-2xl flex-col items-center gap-4">
      <SectionTitle>{title}</SectionTitle>
      <SectionDescription class="max-w-2xl">{description}</SectionDescription>
    </div>
  </SectionContainer>
  <SectionContainer>
    <ul class="grid gap-6 sm:grid-cols-2">
      {features.map((feature) => (
        <li class="flex items-center gap-5 rounded-xl border p-4">
          <Image
            src={feature.image.src}
            alt={feature.image.alt}
            class="size-20 shrink-0 rounded-lg object-cover"
            widths={[160, 320]}
            sizes="80px"
          />
          <div class="flex flex-col gap-1.5">
            <h3 class="text-foreground text-base font-medium">
              {feature.title}
            </h3>
            <p class="text-muted-foreground text-sm leading-relaxed">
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
import type { ImageMetadata } from 'astro'
import { Image } from 'astro:assets'
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  features: {
    title: string
    description: string
    image: {
      src: ImageMetadata
      alt: string
    }
  }[]
}

const { class: className, title, description, features, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col items-center gap-6 text-center">
    <div class="flex max-w-2xl flex-col items-center gap-4">
      <SectionTitle>{title}</SectionTitle>
      <SectionDescription class="max-w-2xl">{description}</SectionDescription>
    </div>
  </SectionContainer>
  <SectionContainer>
    <ul class="grid gap-6 sm:grid-cols-2">
      {features.map((feature) => <li class="flex items-center gap-5 rounded-xl border p-4">
        <Image
          src={feature.image.src}
          alt={feature.image.alt}
          class="size-20 shrink-0 rounded-lg object-cover"
          widths={[160, 320]}
          sizes="80px"
        />
        <div class="flex flex-col gap-1.5">
          <h3 class="text-foreground text-base font-medium">
            {feature.title}
          </h3>
          <p class="text-muted-foreground text-sm leading-relaxed">
            {feature.description}
          </p>
        </div>
      </li>)}
    </ul>
  </SectionContainer>
</Section>

`````
