# externals/fulldev-ui/components/blocks/logos-3.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -17,15 +17,17 @@
 
 <Section class={cn('py-12 lg:py-16', className)} {...props}>
   <SectionContainer>
     <ul class="text-muted-foreground flex flex-wrap items-center justify-center gap-x-12 gap-y-6">
-      {brands.map((brand) => <li>
-        <Logo
-          class={cn(brand.href != null && 'hover:text-foreground transition-colors focus-visible:text-foreground')}
-          href={brand.href}
-        >
-          <LogoText>{brand.name}</LogoText>
-        </Logo>
-      </li>)}
+      {brands.map((brand) => (
+        <li>
+          <Logo
+            class={cn(brand.href != null && 'hover:text-foreground transition-colors focus-visible:text-foreground')}
+            href={brand.href}
+          >
+            <LogoText>{brand.name}</LogoText>
+          </Logo>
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
import { Logo, LogoText } from '@/components/ui/logo'
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  brands: {
    name: string
    href?: string
  }[]
}

const { class: className, brands, ...props } = Astro.props
---

<Section class={cn('py-12 lg:py-16', className)} {...props}>
  <SectionContainer>
    <ul class="text-muted-foreground flex flex-wrap items-center justify-center gap-x-12 gap-y-6">
      {brands.map((brand) => (
        <li>
          <Logo
            class={cn(brand.href != null && 'hover:text-foreground transition-colors focus-visible:text-foreground')}
            href={brand.href}
          >
            <LogoText>{brand.name}</LogoText>
          </Logo>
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
import { Logo, LogoText } from '@/components/ui/logo'
import { Section, SectionContainer } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  brands: {
    name: string
    href?: string
  }[]
}

const { class: className, brands, ...props } = Astro.props
---

<Section class={cn('py-12 lg:py-16', className)} {...props}>
  <SectionContainer>
    <ul class="text-muted-foreground flex flex-wrap items-center justify-center gap-x-12 gap-y-6">
      {brands.map((brand) => <li>
        <Logo
          class={cn(brand.href != null && 'hover:text-foreground transition-colors focus-visible:text-foreground')}
          href={brand.href}
        >
          <LogoText>{brand.name}</LogoText>
        </Logo>
      </li>)}
    </ul>
  </SectionContainer>
</Section>

`````
