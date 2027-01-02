# externals/fulldev-ui/components/blocks/footer-2.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -46,24 +46,27 @@
       <p class="text-muted-foreground max-w-md text-sm leading-relaxed">
         {description}
       </p>
       <nav aria-label={navigationLabel} class="flex flex-wrap items-center justify-center gap-x-6 gap-y-2">
-        {links.map((link) => <a
-          href={link.href}
-          class="text-muted-foreground hover:text-foreground text-sm transition-colors"
-        >
-          {link.label}
-        </a>)}
+        {links.map((link) => (
+          <a href={link.href} class="text-muted-foreground hover:text-foreground text-sm transition-colors">
+            {link.label}
+          </a>
+        ))}
       </nav>
-      {socials.length > 0 && <div class="flex items-center justify-center gap-3">
-        {socials.map((social) => <a
-          href={social.href}
-          class="text-muted-foreground hover:text-foreground transition-colors"
-          aria-label={social.label}
-        >
-          <Icon name={social.icon} href={social.href} class="size-4" />
-        </a>)}
-      </div>}
+      {socials.length > 0 && (
+        <div class="flex items-center justify-center gap-3">
+          {socials.map((social) => (
+            <a
+              href={social.href}
+              class="text-muted-foreground hover:text-foreground transition-colors"
+              aria-label={social.label}
+            >
+              <Icon name={social.icon} href={social.href} class="size-4" />
+            </a>
+          ))}
+        </div>
+      )}
       <Separator />
       <p class="text-muted-foreground text-sm">{copyright}</p>
     </SectionContainer>
   </Section>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Icon } from '@/components/ui/icon'
import { Logo, LogoText } from '@/components/ui/logo'
import { Section, SectionContainer } from '@/components/ui/section'
import { Separator } from '@/components/ui/separator'

type Props = HTMLAttributes<'footer'> & {
  brandName: string
  brandHref: string
  description: string
  links: {
    label: string
    href: string
  }[]
  socials: {
    label: string
    href: string
    icon?: string
  }[]
  copyright: string
  navigationLabel: string
}

const {
  class: className,
  brandName,
  brandHref,
  description,
  links,
  socials,
  copyright,
  navigationLabel,
  ...props
} = Astro.props
---

<footer class={cn('', className)} {...props}>
  <Section class="py-12 lg:py-16">
    <SectionContainer class="flex flex-col gap-8 items-center text-center">
      <Logo href={brandHref}>
        <LogoText>{brandName}</LogoText>
      </Logo>
      <p class="text-muted-foreground max-w-md text-sm leading-relaxed">
        {description}
      </p>
      <nav aria-label={navigationLabel} class="flex flex-wrap items-center justify-center gap-x-6 gap-y-2">
        {links.map((link) => (
          <a href={link.href} class="text-muted-foreground hover:text-foreground text-sm transition-colors">
            {link.label}
          </a>
        ))}
      </nav>
      {socials.length > 0 && (
        <div class="flex items-center justify-center gap-3">
          {socials.map((social) => (
            <a
              href={social.href}
              class="text-muted-foreground hover:text-foreground transition-colors"
              aria-label={social.label}
            >
              <Icon name={social.icon} href={social.href} class="size-4" />
            </a>
          ))}
        </div>
      )}
      <Separator />
      <p class="text-muted-foreground text-sm">{copyright}</p>
    </SectionContainer>
  </Section>
</footer>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Icon } from '@/components/ui/icon'
import { Logo, LogoText } from '@/components/ui/logo'
import { Section, SectionContainer } from '@/components/ui/section'
import { Separator } from '@/components/ui/separator'

type Props = HTMLAttributes<'footer'> & {
  brandName: string
  brandHref: string
  description: string
  links: {
    label: string
    href: string
  }[]
  socials: {
    label: string
    href: string
    icon?: string
  }[]
  copyright: string
  navigationLabel: string
}

const {
  class: className,
  brandName,
  brandHref,
  description,
  links,
  socials,
  copyright,
  navigationLabel,
  ...props
} = Astro.props
---

<footer class={cn('', className)} {...props}>
  <Section class="py-12 lg:py-16">
    <SectionContainer class="flex flex-col gap-8 items-center text-center">
      <Logo href={brandHref}>
        <LogoText>{brandName}</LogoText>
      </Logo>
      <p class="text-muted-foreground max-w-md text-sm leading-relaxed">
        {description}
      </p>
      <nav aria-label={navigationLabel} class="flex flex-wrap items-center justify-center gap-x-6 gap-y-2">
        {links.map((link) => <a
          href={link.href}
          class="text-muted-foreground hover:text-foreground text-sm transition-colors"
        >
          {link.label}
        </a>)}
      </nav>
      {socials.length > 0 && <div class="flex items-center justify-center gap-3">
        {socials.map((social) => <a
          href={social.href}
          class="text-muted-foreground hover:text-foreground transition-colors"
          aria-label={social.label}
        >
          <Icon name={social.icon} href={social.href} class="size-4" />
        </a>)}
      </div>}
      <Separator />
      <p class="text-muted-foreground text-sm">{copyright}</p>
    </SectionContainer>
  </Section>
</footer>

`````
