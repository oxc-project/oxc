# externals/fulldev-ui/components/blocks/header-3.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -66,27 +66,31 @@
     </HeaderGroup>
     <HeaderGroup class="ml-auto hidden justify-end gap-1 lg:flex">
       <NavigationMenu aria-label={navigationLabel} class="hidden max-w-none justify-end lg:flex">
         <NavigationMenuList>
-          {navigation.map((item, index) => <NavigationMenuItem value={`nav-${index}`}>
-            <NavigationMenuLink href={item.href} active={item.active}>
-              {item.label}
-            </NavigationMenuLink>
-          </NavigationMenuItem>)}
+          {navigation.map((item, index) => (
+            <NavigationMenuItem value={`nav-${index}`}>
+              <NavigationMenuLink href={item.href} active={item.active}>
+                {item.label}
+              </NavigationMenuLink>
+            </NavigationMenuItem>
+          ))}
         </NavigationMenuList>
       </NavigationMenu>
       <Separator orientation="vertical" class="mx-1 hidden h-5 self-center lg:block" />
-      {buttons.map(({ label, href, icon, target }, index) => <Button
-        as="a"
-        {href}
-        {target}
-        rel={target === '_blank' ? 'noreferrer' : undefined}
-        size="sm"
-        variant={index === buttons.length - 1 ? 'default' : 'ghost'}
-      >
-        {icon && <Icon name={icon} />}
-        {label}
-      </Button>)}
+      {buttons.map(({ label, href, icon, target }, index) => (
+        <Button
+          as="a"
+          {href}
+          {target}
+          rel={target === '_blank' ? 'noreferrer' : undefined}
+          size="sm"
+          variant={index === buttons.length - 1 ? 'default' : 'ghost'}
+        >
+          {icon && <Icon name={icon} />}
+          {label}
+        </Button>
+      ))}
     </HeaderGroup>
     <Sheet class="lg:hidden">
       <SheetTrigger variant="ghost" size="icon-sm" class="ml-auto" aria-label={menu.label}>
         <Icon name="menu" />
@@ -97,31 +101,37 @@
           <SheetDescription>{menu.description}</SheetDescription>
         </SheetHeader>
         <div class="flex h-full flex-col gap-6 px-4 py-12">
           <nav aria-label={menu.title} class="flex flex-col gap-1">
-            {navigation.map((item) => <SheetClose
-              as="a"
-              href={item.href}
-              aria-current={item.active ? 'page' : undefined}
-              variant="ghost"
-              class="justify-start"
-            >
-              {item.label}
-            </SheetClose>)}
+            {navigation.map((item) => (
+              <SheetClose
+                as="a"
+                href={item.href}
+                aria-current={item.active ? 'page' : undefined}
+                variant="ghost"
+                class="justify-start"
+              >
+                {item.label}
+              </SheetClose>
+            ))}
           </nav>
           {buttons.length > 0 && <Separator />}
-          {buttons.length > 0 && <div class="mt-auto flex flex-col gap-2">
-            {buttons.map(({ label, href, icon, target }, index) => <SheetClose
-              as="a"
-              {href}
-              {target}
-              rel={target === '_blank' ? 'noreferrer' : undefined}
-              variant={index === buttons.length - 1 ? 'default' : 'outline'}
-            >
-              {icon && <Icon name={icon} />}
-              {label}
-            </SheetClose>)}
-          </div>}
+          {buttons.length > 0 && (
+            <div class="mt-auto flex flex-col gap-2">
+              {buttons.map(({ label, href, icon, target }, index) => (
+                <SheetClose
+                  as="a"
+                  {href}
+                  {target}
+                  rel={target === '_blank' ? 'noreferrer' : undefined}
+                  variant={index === buttons.length - 1 ? 'default' : 'outline'}
+                >
+                  {icon && <Icon name={icon} />}
+                  {label}
+                </SheetClose>
+              ))}
+            </div>
+          )}
         </div>
         <SheetClose type="button" variant="ghost" size="icon-sm" class="cn-sheet-close">
           <XIcon />
           <span class="sr-only">{menu.closeLabel}</span>

`````

### Actual (oxfmt)

`````astro
---
import type { ImageMetadata } from 'astro'
import type { HTMLAttributes } from 'astro/types'
import XIcon from '@lucide/astro/icons/x'

import { cn } from '@/lib/utils'
import { Button } from '@/components/ui/button'
import { Header, HeaderContainer, HeaderGroup } from '@/components/ui/header'
import { Icon } from '@/components/ui/icon'
import { Logo, LogoImage, LogoText } from '@/components/ui/logo'
import {
  NavigationMenu,
  NavigationMenuItem,
  NavigationMenuLink,
  NavigationMenuList,
} from '@/components/ui/navigation-menu'
import { Separator } from '@/components/ui/separator'
import {
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from '@/components/ui/sheet'

type Props = HTMLAttributes<'header'> & {
  logo: {
    label: string
    href: string
    src?: ImageMetadata
    srcLight?: ImageMetadata
    srcDark?: ImageMetadata
  }
  navigation: {
    label: string
    href: string
    active?: boolean
  }[]
  buttons: {
    label: string
    href: string
    icon?: string
    target?: '_self' | '_blank'
  }[]
  navigationLabel: string
  menu: {
    label: string
    title: string
    description: string
    closeLabel: string
  }
}

const { class: className, logo, navigation, buttons, navigationLabel, menu, ...props } = Astro.props
---

<Header class={cn('border-b', className)} {...props}>
  <HeaderContainer class="justify-between">
    <HeaderGroup>
      <Logo href={logo.href}>
        <LogoImage src={logo.src} srcLight={logo.srcLight} srcDark={logo.srcDark} alt="" />
        <LogoText>{logo.label}</LogoText>
      </Logo>
    </HeaderGroup>
    <HeaderGroup class="ml-auto hidden justify-end gap-1 lg:flex">
      <NavigationMenu aria-label={navigationLabel} class="hidden max-w-none justify-end lg:flex">
        <NavigationMenuList>
          {navigation.map((item, index) => (
            <NavigationMenuItem value={`nav-${index}`}>
              <NavigationMenuLink href={item.href} active={item.active}>
                {item.label}
              </NavigationMenuLink>
            </NavigationMenuItem>
          ))}
        </NavigationMenuList>
      </NavigationMenu>
      <Separator orientation="vertical" class="mx-1 hidden h-5 self-center lg:block" />
      {buttons.map(({ label, href, icon, target }, index) => (
        <Button
          as="a"
          {href}
          {target}
          rel={target === '_blank' ? 'noreferrer' : undefined}
          size="sm"
          variant={index === buttons.length - 1 ? 'default' : 'ghost'}
        >
          {icon && <Icon name={icon} />}
          {label}
        </Button>
      ))}
    </HeaderGroup>
    <Sheet class="lg:hidden">
      <SheetTrigger variant="ghost" size="icon-sm" class="ml-auto" aria-label={menu.label}>
        <Icon name="menu" />
      </SheetTrigger>
      <SheetContent side="right" showCloseButton={false} class="p-0">
        <SheetHeader class="sr-only">
          <SheetTitle>{menu.title}</SheetTitle>
          <SheetDescription>{menu.description}</SheetDescription>
        </SheetHeader>
        <div class="flex h-full flex-col gap-6 px-4 py-12">
          <nav aria-label={menu.title} class="flex flex-col gap-1">
            {navigation.map((item) => (
              <SheetClose
                as="a"
                href={item.href}
                aria-current={item.active ? 'page' : undefined}
                variant="ghost"
                class="justify-start"
              >
                {item.label}
              </SheetClose>
            ))}
          </nav>
          {buttons.length > 0 && <Separator />}
          {buttons.length > 0 && (
            <div class="mt-auto flex flex-col gap-2">
              {buttons.map(({ label, href, icon, target }, index) => (
                <SheetClose
                  as="a"
                  {href}
                  {target}
                  rel={target === '_blank' ? 'noreferrer' : undefined}
                  variant={index === buttons.length - 1 ? 'default' : 'outline'}
                >
                  {icon && <Icon name={icon} />}
                  {label}
                </SheetClose>
              ))}
            </div>
          )}
        </div>
        <SheetClose type="button" variant="ghost" size="icon-sm" class="cn-sheet-close">
          <XIcon />
          <span class="sr-only">{menu.closeLabel}</span>
        </SheetClose>
      </SheetContent>
    </Sheet>
  </HeaderContainer>
</Header>

`````

### Expected (prettier)

`````astro
---
import type { ImageMetadata } from 'astro'
import type { HTMLAttributes } from 'astro/types'
import XIcon from '@lucide/astro/icons/x'

import { cn } from '@/lib/utils'
import { Button } from '@/components/ui/button'
import { Header, HeaderContainer, HeaderGroup } from '@/components/ui/header'
import { Icon } from '@/components/ui/icon'
import { Logo, LogoImage, LogoText } from '@/components/ui/logo'
import {
  NavigationMenu,
  NavigationMenuItem,
  NavigationMenuLink,
  NavigationMenuList,
} from '@/components/ui/navigation-menu'
import { Separator } from '@/components/ui/separator'
import {
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from '@/components/ui/sheet'

type Props = HTMLAttributes<'header'> & {
  logo: {
    label: string
    href: string
    src?: ImageMetadata
    srcLight?: ImageMetadata
    srcDark?: ImageMetadata
  }
  navigation: {
    label: string
    href: string
    active?: boolean
  }[]
  buttons: {
    label: string
    href: string
    icon?: string
    target?: '_self' | '_blank'
  }[]
  navigationLabel: string
  menu: {
    label: string
    title: string
    description: string
    closeLabel: string
  }
}

const { class: className, logo, navigation, buttons, navigationLabel, menu, ...props } = Astro.props
---

<Header class={cn('border-b', className)} {...props}>
  <HeaderContainer class="justify-between">
    <HeaderGroup>
      <Logo href={logo.href}>
        <LogoImage src={logo.src} srcLight={logo.srcLight} srcDark={logo.srcDark} alt="" />
        <LogoText>{logo.label}</LogoText>
      </Logo>
    </HeaderGroup>
    <HeaderGroup class="ml-auto hidden justify-end gap-1 lg:flex">
      <NavigationMenu aria-label={navigationLabel} class="hidden max-w-none justify-end lg:flex">
        <NavigationMenuList>
          {navigation.map((item, index) => <NavigationMenuItem value={`nav-${index}`}>
            <NavigationMenuLink href={item.href} active={item.active}>
              {item.label}
            </NavigationMenuLink>
          </NavigationMenuItem>)}
        </NavigationMenuList>
      </NavigationMenu>
      <Separator orientation="vertical" class="mx-1 hidden h-5 self-center lg:block" />
      {buttons.map(({ label, href, icon, target }, index) => <Button
        as="a"
        {href}
        {target}
        rel={target === '_blank' ? 'noreferrer' : undefined}
        size="sm"
        variant={index === buttons.length - 1 ? 'default' : 'ghost'}
      >
        {icon && <Icon name={icon} />}
        {label}
      </Button>)}
    </HeaderGroup>
    <Sheet class="lg:hidden">
      <SheetTrigger variant="ghost" size="icon-sm" class="ml-auto" aria-label={menu.label}>
        <Icon name="menu" />
      </SheetTrigger>
      <SheetContent side="right" showCloseButton={false} class="p-0">
        <SheetHeader class="sr-only">
          <SheetTitle>{menu.title}</SheetTitle>
          <SheetDescription>{menu.description}</SheetDescription>
        </SheetHeader>
        <div class="flex h-full flex-col gap-6 px-4 py-12">
          <nav aria-label={menu.title} class="flex flex-col gap-1">
            {navigation.map((item) => <SheetClose
              as="a"
              href={item.href}
              aria-current={item.active ? 'page' : undefined}
              variant="ghost"
              class="justify-start"
            >
              {item.label}
            </SheetClose>)}
          </nav>
          {buttons.length > 0 && <Separator />}
          {buttons.length > 0 && <div class="mt-auto flex flex-col gap-2">
            {buttons.map(({ label, href, icon, target }, index) => <SheetClose
              as="a"
              {href}
              {target}
              rel={target === '_blank' ? 'noreferrer' : undefined}
              variant={index === buttons.length - 1 ? 'default' : 'outline'}
            >
              {icon && <Icon name={icon} />}
              {label}
            </SheetClose>)}
          </div>}
        </div>
        <SheetClose type="button" variant="ghost" size="icon-sm" class="cn-sheet-close">
          <XIcon />
          <span class="sr-only">{menu.closeLabel}</span>
        </SheetClose>
      </SheetContent>
    </Sheet>
  </HeaderContainer>
</Header>

`````
