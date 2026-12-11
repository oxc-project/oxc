# externals/fulldev-ui/components/blocks/sidebar-1.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -230,69 +230,65 @@
                 const hasMenu =
                   !isHome &&
                   breadcrumb.menu.some((menuItem) => normalizePath(menuItem.href) === normalizePath(item.href))
 
-                return (
-                  <>
-                    {index > 0 && <BreadcrumbSeparator>/</BreadcrumbSeparator>}
-                    <BreadcrumbItem>
-                      {hasMenu ? (
-                        <DropdownMenu>
-                          <DropdownMenuTrigger
-                            aria-current={isLast ? 'page' : undefined}
-                            class={cn(
-                              'hover:text-foreground inline-flex items-center gap-1 transition-colors',
-                              isLast && 'text-foreground',
-                            )}
-                          >
-                            {item.label}
-                            <ChevronDownIcon class="size-3.5 opacity-70" aria-hidden="true" />
-                          </DropdownMenuTrigger>
-                          <DropdownMenuContent align="start">
-                            <DropdownMenuGroup>
-                              {breadcrumb.menu.map((menuItem) => <DropdownMenuItem
-                                href={menuItem.href}
-                                aria-current={normalizePath(menuItem.href) === currentPath ? 'page' : undefined}
-                                class="aria-[current=page]:text-foreground"
-                              >
-                                {menuItem.label}
-                              </DropdownMenuItem>)}
-                            </DropdownMenuGroup>
-                          </DropdownMenuContent>
-                        </DropdownMenu>
-                      ) : isLast ? (
-                        <BreadcrumbPage>{item.label}</BreadcrumbPage>
-                      ) : (
-                        <BreadcrumbLink href={item.href}>
-                          {item.label}
-                        </BreadcrumbLink>
-                      )}
-                    </BreadcrumbItem>
-                  </>
-                )
-              })}
-              {breadcrumb.menu.length > 0 && currentPath === '/' && (
-                <>
-                  <BreadcrumbSeparator>/</BreadcrumbSeparator>
+                return <>
+                  {index > 0 && <BreadcrumbSeparator>/</BreadcrumbSeparator>}
                   <BreadcrumbItem>
-                    <DropdownMenu>
-                      <DropdownMenuTrigger
-                        class="hover:text-foreground inline-flex items-center leading-none transition-colors"
-                      >
-                        <BreadcrumbEllipsis />
-                        <span class="sr-only">{labels.breadcrumbMenu}</span>
-                      </DropdownMenuTrigger>
-                      <DropdownMenuContent align="start">
-                        <DropdownMenuGroup>
-                          {breadcrumb.menu.map((item) => <DropdownMenuItem href={item.href}>
-                            {item.label}
-                          </DropdownMenuItem>)}
-                        </DropdownMenuGroup>
-                      </DropdownMenuContent>
-                    </DropdownMenu>
+                    {hasMenu ? (
+                      <DropdownMenu>
+                        <DropdownMenuTrigger
+                          aria-current={isLast ? 'page' : undefined}
+                          class={cn(
+                            'hover:text-foreground inline-flex items-center gap-1 transition-colors',
+                            isLast && 'text-foreground',
+                          )}
+                        >
+                          {item.label}
+                          <ChevronDownIcon class="size-3.5 opacity-70" aria-hidden="true" />
+                        </DropdownMenuTrigger>
+                        <DropdownMenuContent align="start">
+                          <DropdownMenuGroup>
+                            {breadcrumb.menu.map((menuItem) => <DropdownMenuItem
+                              href={menuItem.href}
+                              aria-current={normalizePath(menuItem.href) === currentPath ? 'page' : undefined}
+                              class="aria-[current=page]:text-foreground"
+                            >
+                              {menuItem.label}
+                            </DropdownMenuItem>)}
+                          </DropdownMenuGroup>
+                        </DropdownMenuContent>
+                      </DropdownMenu>
+                    ) : isLast ? (
+                      <BreadcrumbPage>{item.label}</BreadcrumbPage>
+                    ) : (
+                      <BreadcrumbLink href={item.href}>
+                        {item.label}
+                      </BreadcrumbLink>
+                    )}
                   </BreadcrumbItem>
                 </>
-              )}
+              })}
+              {breadcrumb.menu.length > 0 && currentPath === '/' && <>
+                <BreadcrumbSeparator>/</BreadcrumbSeparator>
+                <BreadcrumbItem>
+                  <DropdownMenu>
+                    <DropdownMenuTrigger
+                      class="hover:text-foreground inline-flex items-center leading-none transition-colors"
+                    >
+                      <BreadcrumbEllipsis />
+                      <span class="sr-only">{labels.breadcrumbMenu}</span>
+                    </DropdownMenuTrigger>
+                    <DropdownMenuContent align="start">
+                      <DropdownMenuGroup>
+                        {breadcrumb.menu.map((item) => <DropdownMenuItem href={item.href}>
+                          {item.label}
+                        </DropdownMenuItem>)}
+                      </DropdownMenuGroup>
+                    </DropdownMenuContent>
+                  </DropdownMenu>
+                </BreadcrumbItem>
+              </>}
             </BreadcrumbList>
           </Breadcrumb>
         </HeaderGroup>
         <HeaderGroup class="shrink-0">

`````

### Actual (oxfmt)

`````astro
---
import type { ImageMetadata } from 'astro'
import type { HTMLAttributes } from 'astro/types'
import ChevronDownIcon from '@lucide/astro/icons/chevron-down'
import SearchIcon from '@lucide/astro/icons/search'

import { cn } from '@/lib/utils'
import {
  Breadcrumb,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import {
  Command,
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandShortcut,
} from '@/components/ui/command'
import { DialogTrigger } from '@/components/ui/dialog'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { Header, HeaderContainer, HeaderGroup } from '@/components/ui/header'
import { Icon } from '@/components/ui/icon'
import { Kbd } from '@/components/ui/kbd'
import { LogoImage, LogoText } from '@/components/ui/logo'
import { Separator } from '@/components/ui/separator'
import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  SidebarTrigger,
} from '@/components/ui/sidebar'
import { ThemeToggle } from '@/components/ui/theme-toggle'

type Props = HTMLAttributes<'div'> & {
  currentPath: string
  logo: {
    label: string
    href: string
    src?: ImageMetadata
    srcLight?: ImageMetadata
    srcDark?: ImageMetadata
  }
  search: {
    label: string
    empty: string
    items: {
      label: string
      href: string
      title: string
      path: string
      description: string
      group: string
    }[]
  }
  breadcrumb: {
    items: {
      label: string
      href: string
    }[]
    menu: {
      label: string
      href: string
    }[]
  }
  navigation: {
    label: string
    href: string
    links?: {
      label: string
      href: string
    }[]
  }[]
  githubRepo: string
  githubStars?: number
  labels: {
    sidebar: string
    github: string
    stars: string
    breadcrumb: string
    breadcrumbMenu: string
    sidebarToggle: string
    mobileTitle: string
    mobileDescription: string
    theme: string
    shortcut: {
      mac: string
      other: string
    }
  }
}

const {
  currentPath: rawCurrentPath,
  logo,
  search,
  breadcrumb,
  navigation,
  githubRepo,
  githubStars,
  labels,
  ...props
} = Astro.props

const normalizePath = (path: string) => {
  if (path === '/') return path

  return path.replace(/\/$/, '')
}
const currentPath = normalizePath(rawCurrentPath)
const searchGroups = search.items.reduce<{ label: string; items: typeof search.items }[]>((groups, item) => {
  const group = groups.find((entry) => entry.label === item.group)

  if (group) {
    group.items.push(item)
  } else {
    groups.push({ label: item.group, items: [item] })
  }

  return groups
}, [])

const githubStarsLabel = githubStars === undefined ? labels.stars : new Intl.NumberFormat().format(githubStars)

/* eslint-disable astro/jsx-a11y/no-autofocus -- Focus moves into the search dialog when it opens. */
---

<SidebarProvider {...props}>
  <Sidebar
    aria-label={labels.sidebar}
    collapsible="offcanvas"
    variant="inset"
    mobileTitle={labels.mobileTitle}
    mobileDescription={labels.mobileDescription}
  >
    <SidebarHeader class="flex-col">
      <SidebarMenuButton size="lg" href={logo.href}>
        <LogoImage src={logo.src} srcLight={logo.srcLight} srcDark={logo.srcDark} alt="" />
        <LogoText class="font-semibold">{logo.label}</LogoText>
      </SidebarMenuButton>
      <CommandDialog class="w-full" data-search-dialog title={search.label} description={search.label}>
        <DialogTrigger
          slot="trigger"
          variant="outline"
          size="sm"
          class="w-full justify-start shadow-none"
          aria-keyshortcuts="Meta+K Control+K"
        >
          <SearchIcon data-icon="inline-start" />
          <span class="truncate">{search.label}</span>
          <Kbd
            class="bg-background/80 ml-auto h-4 min-w-4 translate-y-0 px-1 text-[10px]"
            data-search-shortcut
            data-shortcut-mac={labels.shortcut.mac}
            data-shortcut-other={labels.shortcut.other}
          >
            {labels.shortcut.mac}
          </Kbd>
        </DialogTrigger>

        <Command
          class="[&_[data-slot=command-item][data-selected]]:bg-accent [&_[data-slot=command-item][data-selected]]:text-accent-foreground"
        >
          <CommandInput autofocus placeholder={search.label} />
          <CommandList>
            <CommandEmpty>{search.empty}</CommandEmpty>

            {searchGroups.map((group) => <CommandGroup heading={group.label}>
              {group.items.map((item) => <CommandItem
                href={item.href}
                value={`${item.group} ${item.label}`}
                label={item.label}
                keywords={[item.group, item.title, item.path, item.description]}
              >
                {item.label}
                <CommandShortcut>{item.href}</CommandShortcut>
              </CommandItem>)}
            </CommandGroup>)}
          </CommandList>
        </Command>
      </CommandDialog>
    </SidebarHeader>
    <SidebarContent
      class="[mask-image:linear-gradient(to_bottom,transparent,black_1rem,black_calc(100%_-_1rem),transparent)] [-webkit-mask-image:linear-gradient(to_bottom,transparent,black_1rem,black_calc(100%_-_1rem),transparent)] group-data-[collapsible=icon]:[mask-image:none] group-data-[collapsible=icon]:[-webkit-mask-image:none]"
    >
      {navigation.map((group) => <SidebarGroup>
        <SidebarGroupLabel>{group.label}</SidebarGroupLabel>
        <SidebarMenu>
          {(group.links ?? [group]).map((item) => <SidebarMenuItem>
            <SidebarMenuButton href={item.href} isActive={normalizePath(item.href) === currentPath}>
              <span>{item.label}</span>
            </SidebarMenuButton>
          </SidebarMenuItem>)}
        </SidebarMenu>
      </SidebarGroup>)}
    </SidebarContent>
  </Sidebar>
  <SidebarInset>
    <Header class="h-16">
      <HeaderContainer class="max-w-none justify-between">
        <HeaderGroup>
          <SidebarTrigger aria-label={labels.sidebarToggle} />
          <Separator orientation="vertical" class="my-auto mr-2 h-4" />
          <Breadcrumb aria-label={labels.breadcrumb}>
            <BreadcrumbList>
              {breadcrumb.items.map((item, index) => {
                const isLast = index === breadcrumb.items.length - 1
                const isHome = item.href === '/'
                const hasMenu =
                  !isHome &&
                  breadcrumb.menu.some((menuItem) => normalizePath(menuItem.href) === normalizePath(item.href))

                return <>
                  {index > 0 && <BreadcrumbSeparator>/</BreadcrumbSeparator>}
                  <BreadcrumbItem>
                    {hasMenu ? (
                      <DropdownMenu>
                        <DropdownMenuTrigger
                          aria-current={isLast ? 'page' : undefined}
                          class={cn(
                            'hover:text-foreground inline-flex items-center gap-1 transition-colors',
                            isLast && 'text-foreground',
                          )}
                        >
                          {item.label}
                          <ChevronDownIcon class="size-3.5 opacity-70" aria-hidden="true" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align="start">
                          <DropdownMenuGroup>
                            {breadcrumb.menu.map((menuItem) => <DropdownMenuItem
                              href={menuItem.href}
                              aria-current={normalizePath(menuItem.href) === currentPath ? 'page' : undefined}
                              class="aria-[current=page]:text-foreground"
                            >
                              {menuItem.label}
                            </DropdownMenuItem>)}
                          </DropdownMenuGroup>
                        </DropdownMenuContent>
                      </DropdownMenu>
                    ) : isLast ? (
                      <BreadcrumbPage>{item.label}</BreadcrumbPage>
                    ) : (
                      <BreadcrumbLink href={item.href}>
                        {item.label}
                      </BreadcrumbLink>
                    )}
                  </BreadcrumbItem>
                </>
              })}
              {breadcrumb.menu.length > 0 && currentPath === '/' && <>
                <BreadcrumbSeparator>/</BreadcrumbSeparator>
                <BreadcrumbItem>
                  <DropdownMenu>
                    <DropdownMenuTrigger
                      class="hover:text-foreground inline-flex items-center leading-none transition-colors"
                    >
                      <BreadcrumbEllipsis />
                      <span class="sr-only">{labels.breadcrumbMenu}</span>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="start">
                      <DropdownMenuGroup>
                        {breadcrumb.menu.map((item) => <DropdownMenuItem href={item.href}>
                          {item.label}
                        </DropdownMenuItem>)}
                      </DropdownMenuGroup>
                    </DropdownMenuContent>
                  </DropdownMenu>
                </BreadcrumbItem>
              </>}
            </BreadcrumbList>
          </Breadcrumb>
        </HeaderGroup>
        <HeaderGroup class="shrink-0">
          <Button as="a" href={`https://github.com/${githubRepo}`} size="sm" variant="ghost">
            <Icon name="github" />
            <span class="sr-only">{labels.github}</span>
            <span class="hidden sm:inline">{githubStarsLabel}</span>
          </Button>
          <ThemeToggle aria-label={labels.theme} />
        </HeaderGroup>
      </HeaderContainer>
    </Header>
    <slot />
  </SidebarInset>
</SidebarProvider>

<script>
  const isMac = /Mac|iPhone|iPad|iPod/i.test(navigator.platform || navigator.userAgent)

  document.querySelectorAll<HTMLElement>('[data-search-shortcut]').forEach((shortcut) => {
    shortcut.textContent = (isMac ? shortcut.dataset.shortcutMac : shortcut.dataset.shortcutOther) ?? null
  })

  document.addEventListener('keydown', (event) => {
    if (event.key.toLowerCase() !== 'k') return
    if (event.shiftKey || event.altKey) return

    const dialog = document.querySelector('[data-search-dialog]')
    const isSearchShortcut = isMac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey

    if (!dialog || dialog.hasAttribute('data-open') || !isSearchShortcut) return

    event.preventDefault()
    dialog.dispatchEvent(new CustomEvent('dialog:set', { detail: { open: true } }))
  })
</script>

`````

### Expected (prettier)

`````astro
---
import type { ImageMetadata } from 'astro'
import type { HTMLAttributes } from 'astro/types'
import ChevronDownIcon from '@lucide/astro/icons/chevron-down'
import SearchIcon from '@lucide/astro/icons/search'

import { cn } from '@/lib/utils'
import {
  Breadcrumb,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from '@/components/ui/breadcrumb'
import { Button } from '@/components/ui/button'
import {
  Command,
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandShortcut,
} from '@/components/ui/command'
import { DialogTrigger } from '@/components/ui/dialog'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { Header, HeaderContainer, HeaderGroup } from '@/components/ui/header'
import { Icon } from '@/components/ui/icon'
import { Kbd } from '@/components/ui/kbd'
import { LogoImage, LogoText } from '@/components/ui/logo'
import { Separator } from '@/components/ui/separator'
import {
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  SidebarTrigger,
} from '@/components/ui/sidebar'
import { ThemeToggle } from '@/components/ui/theme-toggle'

type Props = HTMLAttributes<'div'> & {
  currentPath: string
  logo: {
    label: string
    href: string
    src?: ImageMetadata
    srcLight?: ImageMetadata
    srcDark?: ImageMetadata
  }
  search: {
    label: string
    empty: string
    items: {
      label: string
      href: string
      title: string
      path: string
      description: string
      group: string
    }[]
  }
  breadcrumb: {
    items: {
      label: string
      href: string
    }[]
    menu: {
      label: string
      href: string
    }[]
  }
  navigation: {
    label: string
    href: string
    links?: {
      label: string
      href: string
    }[]
  }[]
  githubRepo: string
  githubStars?: number
  labels: {
    sidebar: string
    github: string
    stars: string
    breadcrumb: string
    breadcrumbMenu: string
    sidebarToggle: string
    mobileTitle: string
    mobileDescription: string
    theme: string
    shortcut: {
      mac: string
      other: string
    }
  }
}

const {
  currentPath: rawCurrentPath,
  logo,
  search,
  breadcrumb,
  navigation,
  githubRepo,
  githubStars,
  labels,
  ...props
} = Astro.props

const normalizePath = (path: string) => {
  if (path === '/') return path

  return path.replace(/\/$/, '')
}
const currentPath = normalizePath(rawCurrentPath)
const searchGroups = search.items.reduce<{ label: string; items: typeof search.items }[]>((groups, item) => {
  const group = groups.find((entry) => entry.label === item.group)

  if (group) {
    group.items.push(item)
  } else {
    groups.push({ label: item.group, items: [item] })
  }

  return groups
}, [])

const githubStarsLabel = githubStars === undefined ? labels.stars : new Intl.NumberFormat().format(githubStars)

/* eslint-disable astro/jsx-a11y/no-autofocus -- Focus moves into the search dialog when it opens. */
---

<SidebarProvider {...props}>
  <Sidebar
    aria-label={labels.sidebar}
    collapsible="offcanvas"
    variant="inset"
    mobileTitle={labels.mobileTitle}
    mobileDescription={labels.mobileDescription}
  >
    <SidebarHeader class="flex-col">
      <SidebarMenuButton size="lg" href={logo.href}>
        <LogoImage src={logo.src} srcLight={logo.srcLight} srcDark={logo.srcDark} alt="" />
        <LogoText class="font-semibold">{logo.label}</LogoText>
      </SidebarMenuButton>
      <CommandDialog class="w-full" data-search-dialog title={search.label} description={search.label}>
        <DialogTrigger
          slot="trigger"
          variant="outline"
          size="sm"
          class="w-full justify-start shadow-none"
          aria-keyshortcuts="Meta+K Control+K"
        >
          <SearchIcon data-icon="inline-start" />
          <span class="truncate">{search.label}</span>
          <Kbd
            class="bg-background/80 ml-auto h-4 min-w-4 translate-y-0 px-1 text-[10px]"
            data-search-shortcut
            data-shortcut-mac={labels.shortcut.mac}
            data-shortcut-other={labels.shortcut.other}
          >
            {labels.shortcut.mac}
          </Kbd>
        </DialogTrigger>

        <Command
          class="[&_[data-slot=command-item][data-selected]]:bg-accent [&_[data-slot=command-item][data-selected]]:text-accent-foreground"
        >
          <CommandInput autofocus placeholder={search.label} />
          <CommandList>
            <CommandEmpty>{search.empty}</CommandEmpty>

            {searchGroups.map((group) => <CommandGroup heading={group.label}>
              {group.items.map((item) => <CommandItem
                href={item.href}
                value={`${item.group} ${item.label}`}
                label={item.label}
                keywords={[item.group, item.title, item.path, item.description]}
              >
                {item.label}
                <CommandShortcut>{item.href}</CommandShortcut>
              </CommandItem>)}
            </CommandGroup>)}
          </CommandList>
        </Command>
      </CommandDialog>
    </SidebarHeader>
    <SidebarContent
      class="[mask-image:linear-gradient(to_bottom,transparent,black_1rem,black_calc(100%_-_1rem),transparent)] [-webkit-mask-image:linear-gradient(to_bottom,transparent,black_1rem,black_calc(100%_-_1rem),transparent)] group-data-[collapsible=icon]:[mask-image:none] group-data-[collapsible=icon]:[-webkit-mask-image:none]"
    >
      {navigation.map((group) => <SidebarGroup>
        <SidebarGroupLabel>{group.label}</SidebarGroupLabel>
        <SidebarMenu>
          {(group.links ?? [group]).map((item) => <SidebarMenuItem>
            <SidebarMenuButton href={item.href} isActive={normalizePath(item.href) === currentPath}>
              <span>{item.label}</span>
            </SidebarMenuButton>
          </SidebarMenuItem>)}
        </SidebarMenu>
      </SidebarGroup>)}
    </SidebarContent>
  </Sidebar>
  <SidebarInset>
    <Header class="h-16">
      <HeaderContainer class="max-w-none justify-between">
        <HeaderGroup>
          <SidebarTrigger aria-label={labels.sidebarToggle} />
          <Separator orientation="vertical" class="my-auto mr-2 h-4" />
          <Breadcrumb aria-label={labels.breadcrumb}>
            <BreadcrumbList>
              {breadcrumb.items.map((item, index) => {
                const isLast = index === breadcrumb.items.length - 1
                const isHome = item.href === '/'
                const hasMenu =
                  !isHome &&
                  breadcrumb.menu.some((menuItem) => normalizePath(menuItem.href) === normalizePath(item.href))

                return (
                  <>
                    {index > 0 && <BreadcrumbSeparator>/</BreadcrumbSeparator>}
                    <BreadcrumbItem>
                      {hasMenu ? (
                        <DropdownMenu>
                          <DropdownMenuTrigger
                            aria-current={isLast ? 'page' : undefined}
                            class={cn(
                              'hover:text-foreground inline-flex items-center gap-1 transition-colors',
                              isLast && 'text-foreground',
                            )}
                          >
                            {item.label}
                            <ChevronDownIcon class="size-3.5 opacity-70" aria-hidden="true" />
                          </DropdownMenuTrigger>
                          <DropdownMenuContent align="start">
                            <DropdownMenuGroup>
                              {breadcrumb.menu.map((menuItem) => <DropdownMenuItem
                                href={menuItem.href}
                                aria-current={normalizePath(menuItem.href) === currentPath ? 'page' : undefined}
                                class="aria-[current=page]:text-foreground"
                              >
                                {menuItem.label}
                              </DropdownMenuItem>)}
                            </DropdownMenuGroup>
                          </DropdownMenuContent>
                        </DropdownMenu>
                      ) : isLast ? (
                        <BreadcrumbPage>{item.label}</BreadcrumbPage>
                      ) : (
                        <BreadcrumbLink href={item.href}>
                          {item.label}
                        </BreadcrumbLink>
                      )}
                    </BreadcrumbItem>
                  </>
                )
              })}
              {breadcrumb.menu.length > 0 && currentPath === '/' && (
                <>
                  <BreadcrumbSeparator>/</BreadcrumbSeparator>
                  <BreadcrumbItem>
                    <DropdownMenu>
                      <DropdownMenuTrigger
                        class="hover:text-foreground inline-flex items-center leading-none transition-colors"
                      >
                        <BreadcrumbEllipsis />
                        <span class="sr-only">{labels.breadcrumbMenu}</span>
                      </DropdownMenuTrigger>
                      <DropdownMenuContent align="start">
                        <DropdownMenuGroup>
                          {breadcrumb.menu.map((item) => <DropdownMenuItem href={item.href}>
                            {item.label}
                          </DropdownMenuItem>)}
                        </DropdownMenuGroup>
                      </DropdownMenuContent>
                    </DropdownMenu>
                  </BreadcrumbItem>
                </>
              )}
            </BreadcrumbList>
          </Breadcrumb>
        </HeaderGroup>
        <HeaderGroup class="shrink-0">
          <Button as="a" href={`https://github.com/${githubRepo}`} size="sm" variant="ghost">
            <Icon name="github" />
            <span class="sr-only">{labels.github}</span>
            <span class="hidden sm:inline">{githubStarsLabel}</span>
          </Button>
          <ThemeToggle aria-label={labels.theme} />
        </HeaderGroup>
      </HeaderContainer>
    </Header>
    <slot />
  </SidebarInset>
</SidebarProvider>

<script>
  const isMac = /Mac|iPhone|iPad|iPod/i.test(navigator.platform || navigator.userAgent)

  document.querySelectorAll<HTMLElement>('[data-search-shortcut]').forEach((shortcut) => {
    shortcut.textContent = (isMac ? shortcut.dataset.shortcutMac : shortcut.dataset.shortcutOther) ?? null
  })

  document.addEventListener('keydown', (event) => {
    if (event.key.toLowerCase() !== 'k') return
    if (event.shiftKey || event.altKey) return

    const dialog = document.querySelector('[data-search-dialog]')
    const isSearchShortcut = isMac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey

    if (!dialog || dialog.hasAttribute('data-open') || !isSearchShortcut) return

    event.preventDefault()
    dialog.dispatchEvent(new CustomEvent('dialog:set', { detail: { open: true } }))
  })
</script>

`````
