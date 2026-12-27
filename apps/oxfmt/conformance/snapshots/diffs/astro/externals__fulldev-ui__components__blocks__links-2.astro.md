# externals/fulldev-ui/components/blocks/links-2.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -29,21 +29,23 @@
       </p>
     </div>
 
     <div class="grid gap-2 md:grid-cols-2 xl:grid-cols-3">
-      {links.map((item) => <a
-        href={item.href}
-        class="bg-muted/40 hover:bg-muted/60 focus-visible:ring-ring/50 group/link rounded-lg px-4 py-4 transition-colors focus-visible:ring-2 focus-visible:outline-none"
-      >
-        <span class="flex min-w-0 items-center justify-between gap-3">
-          <span class="text-sm font-medium">{item.title}</span>
-          <ArrowRightIcon
-            class="text-muted-foreground size-3.5 shrink-0 transition-transform group-hover/link:translate-x-0.5"
-          />
-        </span>
-        <span class="text-muted-foreground mt-1 block text-sm leading-6">
-          {item.description}
-        </span>
-      </a>)}
+      {links.map((item) => (
+        <a
+          href={item.href}
+          class="bg-muted/40 hover:bg-muted/60 focus-visible:ring-ring/50 group/link rounded-lg px-4 py-4 transition-colors focus-visible:ring-2 focus-visible:outline-none"
+        >
+          <span class="flex min-w-0 items-center justify-between gap-3">
+            <span class="text-sm font-medium">{item.title}</span>
+            <ArrowRightIcon
+              class="text-muted-foreground size-3.5 shrink-0 transition-transform group-hover/link:translate-x-0.5"
+            />
+          </span>
+          <span class="text-muted-foreground mt-1 block text-sm leading-6">
+            {item.description}
+          </span>
+        </a>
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
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  links: {
    href: string
    title: string
    description: string
  }[]
}

const { class: className, title, description, links, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-10">
    <div class="flex min-w-0 flex-col gap-4 border-b pb-8">
      <h2 class="text-foreground text-2xl font-semibold tracking-tight text-balance sm:text-3xl">
        {title}
      </h2>
      <p class="text-muted-foreground max-w-2xl text-base leading-7">
        {description}
      </p>
    </div>

    <div class="grid gap-2 md:grid-cols-2 xl:grid-cols-3">
      {links.map((item) => (
        <a
          href={item.href}
          class="bg-muted/40 hover:bg-muted/60 focus-visible:ring-ring/50 group/link rounded-lg px-4 py-4 transition-colors focus-visible:ring-2 focus-visible:outline-none"
        >
          <span class="flex min-w-0 items-center justify-between gap-3">
            <span class="text-sm font-medium">{item.title}</span>
            <ArrowRightIcon
              class="text-muted-foreground size-3.5 shrink-0 transition-transform group-hover/link:translate-x-0.5"
            />
          </span>
          <span class="text-muted-foreground mt-1 block text-sm leading-6">
            {item.description}
          </span>
        </a>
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
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  links: {
    href: string
    title: string
    description: string
  }[]
}

const { class: className, title, description, links, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-10">
    <div class="flex min-w-0 flex-col gap-4 border-b pb-8">
      <h2 class="text-foreground text-2xl font-semibold tracking-tight text-balance sm:text-3xl">
        {title}
      </h2>
      <p class="text-muted-foreground max-w-2xl text-base leading-7">
        {description}
      </p>
    </div>

    <div class="grid gap-2 md:grid-cols-2 xl:grid-cols-3">
      {links.map((item) => <a
        href={item.href}
        class="bg-muted/40 hover:bg-muted/60 focus-visible:ring-ring/50 group/link rounded-lg px-4 py-4 transition-colors focus-visible:ring-2 focus-visible:outline-none"
      >
        <span class="flex min-w-0 items-center justify-between gap-3">
          <span class="text-sm font-medium">{item.title}</span>
          <ArrowRightIcon
            class="text-muted-foreground size-3.5 shrink-0 transition-transform group-hover/link:translate-x-0.5"
          />
        </span>
        <span class="text-muted-foreground mt-1 block text-sm leading-6">
          {item.description}
        </span>
      </a>)}
    </div>
  </SectionContainer>
</Section>

`````
