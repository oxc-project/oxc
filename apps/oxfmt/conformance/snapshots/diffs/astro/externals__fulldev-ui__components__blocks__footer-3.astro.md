# externals/fulldev-ui/components/blocks/footer-3.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -55,41 +55,48 @@
           </Logo>
           <p class="text-muted-foreground max-w-xs text-sm leading-relaxed">
             {description}
           </p>
-          {socials.length > 0 && <div class="flex items-center gap-3">
-            {socials.map((social) => <a
-              href={social.href}
-              class="text-muted-foreground hover:text-foreground transition-colors"
-              aria-label={social.label}
-            >
-              <Icon name={social.icon} href={social.href} class="size-4" />
-            </a>)}
-          </div>}
+          {socials.length > 0 && (
+            <div class="flex items-center gap-3">
+              {socials.map((social) => (
+                <a
+                  href={social.href}
+                  class="text-muted-foreground hover:text-foreground transition-colors"
+                  aria-label={social.label}
+                >
+                  <Icon name={social.icon} href={social.href} class="size-4" />
+                </a>
+              ))}
+            </div>
+          )}
         </div>
         <div class="grid gap-8 sm:grid-cols-3">
-          {columns.map((column) => <div class="flex flex-col gap-3">
-            <h2 class="text-sm font-medium">{column.title}</h2>
-            <ul class="flex flex-col gap-2.5">
-              {column.links.map((link) => <li>
-                <a href={link.href} class="text-muted-foreground hover:text-foreground text-sm transition-colors">
-                  {link.label}
-                </a>
-              </li>)}
-            </ul>
-          </div>)}
+          {columns.map((column) => (
+            <div class="flex flex-col gap-3">
+              <h2 class="text-sm font-medium">{column.title}</h2>
+              <ul class="flex flex-col gap-2.5">
+                {column.links.map((link) => (
+                  <li>
+                    <a href={link.href} class="text-muted-foreground hover:text-foreground text-sm transition-colors">
+                      {link.label}
+                    </a>
+                  </li>
+                ))}
+              </ul>
+            </div>
+          ))}
         </div>
       </div>
       <Separator />
       <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
         <p class="text-muted-foreground text-sm">{copyright}</p>
         <nav aria-label={navigationLabel} class="flex flex-wrap items-center gap-x-5 gap-y-2">
-          {bottomLinks.map((link) => <a
-            href={link.href}
-            class="text-muted-foreground hover:text-foreground text-sm transition-colors"
-          >
-            {link.label}
-          </a>)}
+          {bottomLinks.map((link) => (
+            <a href={link.href} class="text-muted-foreground hover:text-foreground text-sm transition-colors">
+              {link.label}
+            </a>
+          ))}
         </nav>
       </div>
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
  socials: {
    label: string
    href: string
    icon?: string
  }[]
  columns: {
    title: string
    links: {
      label: string
      href: string
    }[]
  }[]
  copyright: string
  bottomLinks: {
    label: string
    href: string
  }[]
  navigationLabel: string
}

const {
  class: className,
  brandName,
  brandHref,
  description,
  socials,
  columns,
  copyright,
  bottomLinks,
  navigationLabel,
  ...props
} = Astro.props
---

<footer class={cn('', className)} {...props}>
  <Section class="py-16 lg:py-20">
    <SectionContainer class="flex flex-col gap-8">
      <div class="grid gap-10 lg:grid-cols-[1fr_2fr]">
        <div class="flex flex-col gap-5">
          <Logo href={brandHref}>
            <LogoText>{brandName}</LogoText>
          </Logo>
          <p class="text-muted-foreground max-w-xs text-sm leading-relaxed">
            {description}
          </p>
          {socials.length > 0 && (
            <div class="flex items-center gap-3">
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
        </div>
        <div class="grid gap-8 sm:grid-cols-3">
          {columns.map((column) => (
            <div class="flex flex-col gap-3">
              <h2 class="text-sm font-medium">{column.title}</h2>
              <ul class="flex flex-col gap-2.5">
                {column.links.map((link) => (
                  <li>
                    <a href={link.href} class="text-muted-foreground hover:text-foreground text-sm transition-colors">
                      {link.label}
                    </a>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </div>
      </div>
      <Separator />
      <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
        <p class="text-muted-foreground text-sm">{copyright}</p>
        <nav aria-label={navigationLabel} class="flex flex-wrap items-center gap-x-5 gap-y-2">
          {bottomLinks.map((link) => (
            <a href={link.href} class="text-muted-foreground hover:text-foreground text-sm transition-colors">
              {link.label}
            </a>
          ))}
        </nav>
      </div>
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
  socials: {
    label: string
    href: string
    icon?: string
  }[]
  columns: {
    title: string
    links: {
      label: string
      href: string
    }[]
  }[]
  copyright: string
  bottomLinks: {
    label: string
    href: string
  }[]
  navigationLabel: string
}

const {
  class: className,
  brandName,
  brandHref,
  description,
  socials,
  columns,
  copyright,
  bottomLinks,
  navigationLabel,
  ...props
} = Astro.props
---

<footer class={cn('', className)} {...props}>
  <Section class="py-16 lg:py-20">
    <SectionContainer class="flex flex-col gap-8">
      <div class="grid gap-10 lg:grid-cols-[1fr_2fr]">
        <div class="flex flex-col gap-5">
          <Logo href={brandHref}>
            <LogoText>{brandName}</LogoText>
          </Logo>
          <p class="text-muted-foreground max-w-xs text-sm leading-relaxed">
            {description}
          </p>
          {socials.length > 0 && <div class="flex items-center gap-3">
            {socials.map((social) => <a
              href={social.href}
              class="text-muted-foreground hover:text-foreground transition-colors"
              aria-label={social.label}
            >
              <Icon name={social.icon} href={social.href} class="size-4" />
            </a>)}
          </div>}
        </div>
        <div class="grid gap-8 sm:grid-cols-3">
          {columns.map((column) => <div class="flex flex-col gap-3">
            <h2 class="text-sm font-medium">{column.title}</h2>
            <ul class="flex flex-col gap-2.5">
              {column.links.map((link) => <li>
                <a href={link.href} class="text-muted-foreground hover:text-foreground text-sm transition-colors">
                  {link.label}
                </a>
              </li>)}
            </ul>
          </div>)}
        </div>
      </div>
      <Separator />
      <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
        <p class="text-muted-foreground text-sm">{copyright}</p>
        <nav aria-label={navigationLabel} class="flex flex-wrap items-center gap-x-5 gap-y-2">
          {bottomLinks.map((link) => <a
            href={link.href}
            class="text-muted-foreground hover:text-foreground text-sm transition-colors"
          >
            {link.label}
          </a>)}
        </nav>
      </div>
    </SectionContainer>
  </Section>
</footer>

`````
