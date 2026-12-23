# externals/fulldev-ui/components/blocks/blocks-1.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -105,87 +105,91 @@
           {description}
         </TypographyLead>
       </div>
       <div class="flex shrink-0 items-center gap-2 self-start">
-        {showCopyButton && <Button
-          id={copyButton?.id}
-          type="button"
-          variant="outline"
-          size="xs"
-          data-source={copyButton?.source}
-          data-blocks-copy
-          aria-label={labels.copyMarkdown}
-        >
-          <Copy class="blocks-copy-icon size-3.5" />
-          <Check class="blocks-check-icon hidden size-3.5" />
-          <span>{labels.copyMarkdown}</span>
-        </Button>}
-        {showOpenButton && <DropdownMenu>
-          <DropdownMenuTrigger class={buttonVariants({ variant: 'outline', size: 'xs' })}>
-            <span>{labels.openIn}</span>
-            <ChevronDown class="size-3.5 opacity-70" />
-          </DropdownMenuTrigger>
-          <DropdownMenuContent align="end" sideOffset={6} class="w-56">
-            <DropdownMenuGroup>
-              {openLinks.map((link) => <DropdownMenuItem href={link.href} target="_blank" rel="noreferrer noopener">
-                {link.icon === 'markdown' && <Markdown class="size-4" fill="currentColor" aria-hidden="true" />}
-                {link.icon === 'chatgpt' && <svg
-                  role="img"
-                  viewBox="0 0 24 24"
-                  fill="currentColor"
-                  class="size-4"
-                  aria-hidden="true"
-                >
-                  <path
-                    d="M22.282 9.821a5.985 5.985 0 0 0-.516-4.91 6.046 6.046 0 0 0-6.51-2.9A6.065 6.065 0 0 0 4.981 4.182a5.985 5.985 0 0 0-3.998 2.9 6.046 6.046 0 0 0 .743 7.097 5.98 5.98 0 0 0 .511 4.91 6.051 6.051 0 0 0 6.515 2.9A5.985 5.985 0 0 0 13.26 24a6.056 6.056 0 0 0 5.772-4.206 5.989 5.989 0 0 0 3.998-2.9 6.056 6.056 0 0 0-.748-7.073ZM13.26 22.43a4.476 4.476 0 0 1-2.876-1.04l.142-.081 4.778-2.758a.795.795 0 0 0 .393-.681v-6.737l2.02 1.169a.071.071 0 0 1 .038.052v5.583a4.504 4.504 0 0 1-4.495 4.494Zm-9.66-4.125a4.471 4.471 0 0 1-.535-3.014l.142.085 4.783 2.758a.771.771 0 0 0 .781 0l5.843-3.368v2.332a.08.08 0 0 1-.034.062L9.74 19.95a4.499 4.499 0 0 1-6.14-1.646ZM2.34 7.896a4.485 4.485 0 0 1 2.366-1.973V11.6a.766.766 0 0 0 .388.677l5.814 3.354-2.02 1.169a.076.076 0 0 1-.071 0l-4.83-2.787A4.504 4.504 0 0 1 2.34 7.872Zm16.596 3.856-5.833-3.388L15.12 7.2a.076.076 0 0 1 .071 0l4.83 2.791a4.494 4.494 0 0 1-.676 8.104v-5.677a.79.79 0 0 0-.407-.667Zm2.011-3.024-.142-.085-4.774-2.782a.776.776 0 0 0-.785 0L9.409 9.23V6.897a.066.066 0 0 1 .028-.061l4.83-2.787a4.499 4.499 0 0 1 6.68 4.66ZM8.307 12.863l-2.02-1.164a.08.08 0 0 1-.038-.057V6.074a4.499 4.499 0 0 1 7.376-3.453l-.142.08-4.778 2.758a.795.795 0 0 0-.393.681Zm1.097-2.365 2.602-1.5 2.607 1.5v2.999l-2.597 1.5-2.607-1.5Z"
-                  />
-                </svg>}
-                {link.icon === 'claude' && <Claude class="size-4" fill="currentColor" aria-hidden="true" />}
-                {link.icon === 'cursor' && <Cursor class="size-4" fill="currentColor" aria-hidden="true" />}
-                <span>{link.label}</span>
-                <ExternalLink class="text-muted-foreground ml-auto size-3.5" />
-              </DropdownMenuItem>)}
-            </DropdownMenuGroup>
-          </DropdownMenuContent>
-        </DropdownMenu>}
+        {showCopyButton && (
+          <Button
+            id={copyButton?.id}
+            type="button"
+            variant="outline"
+            size="xs"
+            data-source={copyButton?.source}
+            data-blocks-copy
+            aria-label={labels.copyMarkdown}
+          >
+            <Copy class="blocks-copy-icon size-3.5" />
+            <Check class="blocks-check-icon hidden size-3.5" />
+            <span>{labels.copyMarkdown}</span>
+          </Button>
+        )}
+        {showOpenButton && (
+          <DropdownMenu>
+            <DropdownMenuTrigger class={buttonVariants({ variant: 'outline', size: 'xs' })}>
+              <span>{labels.openIn}</span>
+              <ChevronDown class="size-3.5 opacity-70" />
+            </DropdownMenuTrigger>
+            <DropdownMenuContent align="end" sideOffset={6} class="w-56">
+              <DropdownMenuGroup>
+                {openLinks.map((link) => (
+                  <DropdownMenuItem href={link.href} target="_blank" rel="noreferrer noopener">
+                    {link.icon === 'markdown' && <Markdown class="size-4" fill="currentColor" aria-hidden="true" />}
+                    {link.icon === 'chatgpt' && (
+                      <svg role="img" viewBox="0 0 24 24" fill="currentColor" class="size-4" aria-hidden="true">
+                        <path
+                          d="M22.282 9.821a5.985 5.985 0 0 0-.516-4.91 6.046 6.046 0 0 0-6.51-2.9A6.065 6.065 0 0 0 4.981 4.182a5.985 5.985 0 0 0-3.998 2.9 6.046 6.046 0 0 0 .743 7.097 5.98 5.98 0 0 0 .511 4.91 6.051 6.051 0 0 0 6.515 2.9A5.985 5.985 0 0 0 13.26 24a6.056 6.056 0 0 0 5.772-4.206 5.989 5.989 0 0 0 3.998-2.9 6.056 6.056 0 0 0-.748-7.073ZM13.26 22.43a4.476 4.476 0 0 1-2.876-1.04l.142-.081 4.778-2.758a.795.795 0 0 0 .393-.681v-6.737l2.02 1.169a.071.071 0 0 1 .038.052v5.583a4.504 4.504 0 0 1-4.495 4.494Zm-9.66-4.125a4.471 4.471 0 0 1-.535-3.014l.142.085 4.783 2.758a.771.771 0 0 0 .781 0l5.843-3.368v2.332a.08.08 0 0 1-.034.062L9.74 19.95a4.499 4.499 0 0 1-6.14-1.646ZM2.34 7.896a4.485 4.485 0 0 1 2.366-1.973V11.6a.766.766 0 0 0 .388.677l5.814 3.354-2.02 1.169a.076.076 0 0 1-.071 0l-4.83-2.787A4.504 4.504 0 0 1 2.34 7.872Zm16.596 3.856-5.833-3.388L15.12 7.2a.076.076 0 0 1 .071 0l4.83 2.791a4.494 4.494 0 0 1-.676 8.104v-5.677a.79.79 0 0 0-.407-.667Zm2.011-3.024-.142-.085-4.774-2.782a.776.776 0 0 0-.785 0L9.409 9.23V6.897a.066.066 0 0 1 .028-.061l4.83-2.787a4.499 4.499 0 0 1 6.68 4.66ZM8.307 12.863l-2.02-1.164a.08.08 0 0 1-.038-.057V6.074a4.499 4.499 0 0 1 7.376-3.453l-.142.08-4.778 2.758a.795.795 0 0 0-.393.681Zm1.097-2.365 2.602-1.5 2.607 1.5v2.999l-2.597 1.5-2.607-1.5Z"
+                        />
+                      </svg>
+                    )}
+                    {link.icon === 'claude' && <Claude class="size-4" fill="currentColor" aria-hidden="true" />}
+                    {link.icon === 'cursor' && <Cursor class="size-4" fill="currentColor" aria-hidden="true" />}
+                    <span>{link.label}</span>
+                    <ExternalLink class="text-muted-foreground ml-auto size-3.5" />
+                  </DropdownMenuItem>
+                ))}
+              </DropdownMenuGroup>
+            </DropdownMenuContent>
+          </DropdownMenu>
+        )}
       </div>
     </header>
 
     <Typography as="article" class="w-full max-w-none">
       <slot />
     </Typography>
 
-    {showPagination && <nav class="flex items-center justify-between gap-3" aria-label={labels.pagination}>
-      {previousPage ? (
-        <Button
-          as="a"
-          href={previousPage.href}
-          variant="outline"
-          class="h-auto min-w-0 items-center justify-start gap-2 px-3 py-2 whitespace-normal"
-        >
-          <ArrowLeft class="size-4" />
-          <span class="truncate text-sm font-medium">
-            {previousPage.title}
-          </span>
-        </Button>
-      ) : (
-        <div aria-hidden="true" />
-      )}
+    {showPagination && (
+      <nav class="flex items-center justify-between gap-3" aria-label={labels.pagination}>
+        {previousPage ? (
+          <Button
+            as="a"
+            href={previousPage.href}
+            variant="outline"
+            class="h-auto min-w-0 items-center justify-start gap-2 px-3 py-2 whitespace-normal"
+          >
+            <ArrowLeft class="size-4" />
+            <span class="truncate text-sm font-medium">
+              {previousPage.title}
+            </span>
+          </Button>
+        ) : (
+          <div aria-hidden="true" />
+        )}
 
-      {nextPage ? (
-        <Button
-          as="a"
-          href={nextPage.href}
-          variant="outline"
-          class="h-auto min-w-0 items-center justify-end gap-2 px-3 py-2 text-right whitespace-normal"
-        >
-          <span class="truncate text-sm font-medium">{nextPage.title}</span>
-          <ArrowRight class="size-4" />
-        </Button>
-      ) : (
-        <div aria-hidden="true" />
-      )}
-    </nav>}
+        {nextPage ? (
+          <Button
+            as="a"
+            href={nextPage.href}
+            variant="outline"
+            class="h-auto min-w-0 items-center justify-end gap-2 px-3 py-2 text-right whitespace-normal"
+          >
+            <span class="truncate text-sm font-medium">{nextPage.title}</span>
+            <ArrowRight class="size-4" />
+          </Button>
+        ) : (
+          <div aria-hidden="true" />
+        )}
+      </nav>
+    )}
   </div>
 </SectionContainer>
 
 <script>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'
import ArrowLeft from '@lucide/astro/icons/arrow-left'
import ArrowRight from '@lucide/astro/icons/arrow-right'
import Check from '@lucide/astro/icons/check'
import ChevronDown from '@lucide/astro/icons/chevron-down'
import Copy from '@lucide/astro/icons/copy'
import ExternalLink from '@lucide/astro/icons/external-link'
import Claude from 'simple-icons/icons/claude.svg'
import Cursor from 'simple-icons/icons/cursor.svg'
import Markdown from 'simple-icons/icons/markdown.svg'

import { cn } from '@/lib/utils'
import { Button, buttonVariants } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { SectionContainer } from '@/components/ui/section'
import { Typography, TypographyH1, TypographyLead } from '@/components/ui/typography'

type Props = HTMLAttributes<'div'> & {
  title: string
  description: string
  copyButton?: {
    id: string
    source: string
  }
  markdownUrl?: string
  previousPage?: {
    href: string
    title: string
  }
  nextPage?: {
    href: string
    title: string
  }
  labels: {
    copyMarkdown: string
    openIn: string
    openInMarkdown: string
    openInChatGPT: string
    openInClaude: string
    openInCursor: string
    assistantPrompt: string
    pagination: string
  }
}

const {
  class: className,
  title,
  description,
  copyButton,
  markdownUrl,
  previousPage,
  nextPage,
  labels,
  ...props
} = Astro.props
const showCopyButton = Boolean(copyButton)
const showOpenButton = Boolean(markdownUrl)
const showPagination = Boolean(previousPage || nextPage)
const openLinks = markdownUrl
  ? [
      {
        label: labels.openInMarkdown,
        href: markdownUrl,
        icon: 'markdown',
      },
      {
        label: labels.openInChatGPT,
        href: `https://chatgpt.com/?hints=search&q=${encodeURIComponent(labels.assistantPrompt)}`,
        icon: 'chatgpt',
      },
      {
        label: labels.openInClaude,
        href: `https://claude.ai/new?q=${encodeURIComponent(labels.assistantPrompt)}`,
        icon: 'claude',
      },
      {
        label: labels.openInCursor,
        href: `https://cursor.com/link/prompt?text=${encodeURIComponent(labels.assistantPrompt)}`,
        icon: 'cursor',
      },
    ]
  : []
---

<SectionContainer
  data-slot="blocks-page"
  class={cn('flex flex-col gap-10 pt-10 pb-10 sm:pt-12 sm:pb-12', className)}
  {...props}
>
  <div class="mx-auto flex w-full max-w-[84rem] flex-col gap-10">
    <header class="flex flex-col gap-4 border-b pb-8 sm:flex-row sm:items-start sm:justify-between">
      <div class="flex max-w-3xl min-w-0 flex-1 flex-col gap-2">
        <TypographyH1 class="text-foreground text-left text-3xl tracking-tight sm:text-4xl">
          {title}
        </TypographyH1>
        <TypographyLead class="max-w-2xl text-base leading-7">
          {description}
        </TypographyLead>
      </div>
      <div class="flex shrink-0 items-center gap-2 self-start">
        {showCopyButton && (
          <Button
            id={copyButton?.id}
            type="button"
            variant="outline"
            size="xs"
            data-source={copyButton?.source}
            data-blocks-copy
            aria-label={labels.copyMarkdown}
          >
            <Copy class="blocks-copy-icon size-3.5" />
            <Check class="blocks-check-icon hidden size-3.5" />
            <span>{labels.copyMarkdown}</span>
          </Button>
        )}
        {showOpenButton && (
          <DropdownMenu>
            <DropdownMenuTrigger class={buttonVariants({ variant: 'outline', size: 'xs' })}>
              <span>{labels.openIn}</span>
              <ChevronDown class="size-3.5 opacity-70" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" sideOffset={6} class="w-56">
              <DropdownMenuGroup>
                {openLinks.map((link) => (
                  <DropdownMenuItem href={link.href} target="_blank" rel="noreferrer noopener">
                    {link.icon === 'markdown' && <Markdown class="size-4" fill="currentColor" aria-hidden="true" />}
                    {link.icon === 'chatgpt' && (
                      <svg role="img" viewBox="0 0 24 24" fill="currentColor" class="size-4" aria-hidden="true">
                        <path
                          d="M22.282 9.821a5.985 5.985 0 0 0-.516-4.91 6.046 6.046 0 0 0-6.51-2.9A6.065 6.065 0 0 0 4.981 4.182a5.985 5.985 0 0 0-3.998 2.9 6.046 6.046 0 0 0 .743 7.097 5.98 5.98 0 0 0 .511 4.91 6.051 6.051 0 0 0 6.515 2.9A5.985 5.985 0 0 0 13.26 24a6.056 6.056 0 0 0 5.772-4.206 5.989 5.989 0 0 0 3.998-2.9 6.056 6.056 0 0 0-.748-7.073ZM13.26 22.43a4.476 4.476 0 0 1-2.876-1.04l.142-.081 4.778-2.758a.795.795 0 0 0 .393-.681v-6.737l2.02 1.169a.071.071 0 0 1 .038.052v5.583a4.504 4.504 0 0 1-4.495 4.494Zm-9.66-4.125a4.471 4.471 0 0 1-.535-3.014l.142.085 4.783 2.758a.771.771 0 0 0 .781 0l5.843-3.368v2.332a.08.08 0 0 1-.034.062L9.74 19.95a4.499 4.499 0 0 1-6.14-1.646ZM2.34 7.896a4.485 4.485 0 0 1 2.366-1.973V11.6a.766.766 0 0 0 .388.677l5.814 3.354-2.02 1.169a.076.076 0 0 1-.071 0l-4.83-2.787A4.504 4.504 0 0 1 2.34 7.872Zm16.596 3.856-5.833-3.388L15.12 7.2a.076.076 0 0 1 .071 0l4.83 2.791a4.494 4.494 0 0 1-.676 8.104v-5.677a.79.79 0 0 0-.407-.667Zm2.011-3.024-.142-.085-4.774-2.782a.776.776 0 0 0-.785 0L9.409 9.23V6.897a.066.066 0 0 1 .028-.061l4.83-2.787a4.499 4.499 0 0 1 6.68 4.66ZM8.307 12.863l-2.02-1.164a.08.08 0 0 1-.038-.057V6.074a4.499 4.499 0 0 1 7.376-3.453l-.142.08-4.778 2.758a.795.795 0 0 0-.393.681Zm1.097-2.365 2.602-1.5 2.607 1.5v2.999l-2.597 1.5-2.607-1.5Z"
                        />
                      </svg>
                    )}
                    {link.icon === 'claude' && <Claude class="size-4" fill="currentColor" aria-hidden="true" />}
                    {link.icon === 'cursor' && <Cursor class="size-4" fill="currentColor" aria-hidden="true" />}
                    <span>{link.label}</span>
                    <ExternalLink class="text-muted-foreground ml-auto size-3.5" />
                  </DropdownMenuItem>
                ))}
              </DropdownMenuGroup>
            </DropdownMenuContent>
          </DropdownMenu>
        )}
      </div>
    </header>

    <Typography as="article" class="w-full max-w-none">
      <slot />
    </Typography>

    {showPagination && (
      <nav class="flex items-center justify-between gap-3" aria-label={labels.pagination}>
        {previousPage ? (
          <Button
            as="a"
            href={previousPage.href}
            variant="outline"
            class="h-auto min-w-0 items-center justify-start gap-2 px-3 py-2 whitespace-normal"
          >
            <ArrowLeft class="size-4" />
            <span class="truncate text-sm font-medium">
              {previousPage.title}
            </span>
          </Button>
        ) : (
          <div aria-hidden="true" />
        )}

        {nextPage ? (
          <Button
            as="a"
            href={nextPage.href}
            variant="outline"
            class="h-auto min-w-0 items-center justify-end gap-2 px-3 py-2 text-right whitespace-normal"
          >
            <span class="truncate text-sm font-medium">{nextPage.title}</span>
            <ArrowRight class="size-4" />
          </Button>
        ) : (
          <div aria-hidden="true" />
        )}
      </nav>
    )}
  </div>
</SectionContainer>

<script>
  document.addEventListener('click', async (event) => {
    if (!(event.target instanceof Element)) return
    const button = event.target.closest('[data-blocks-copy]')
    if (!(button instanceof HTMLButtonElement)) return

    const source = button.dataset.source
    if (!source) return

    try {
      await navigator.clipboard.writeText(source)
      button.querySelector('.blocks-copy-icon')?.classList.add('hidden')
      button.querySelector('.blocks-check-icon')?.classList.remove('hidden')

      window.setTimeout(() => {
        button.querySelector('.blocks-copy-icon')?.classList.remove('hidden')
        button.querySelector('.blocks-check-icon')?.classList.add('hidden')
      }, 1200)
    } catch {
      // Keep the copy state unchanged so the action can be retried.
    }
  })
</script>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'
import ArrowLeft from '@lucide/astro/icons/arrow-left'
import ArrowRight from '@lucide/astro/icons/arrow-right'
import Check from '@lucide/astro/icons/check'
import ChevronDown from '@lucide/astro/icons/chevron-down'
import Copy from '@lucide/astro/icons/copy'
import ExternalLink from '@lucide/astro/icons/external-link'
import Claude from 'simple-icons/icons/claude.svg'
import Cursor from 'simple-icons/icons/cursor.svg'
import Markdown from 'simple-icons/icons/markdown.svg'

import { cn } from '@/lib/utils'
import { Button, buttonVariants } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
import { SectionContainer } from '@/components/ui/section'
import { Typography, TypographyH1, TypographyLead } from '@/components/ui/typography'

type Props = HTMLAttributes<'div'> & {
  title: string
  description: string
  copyButton?: {
    id: string
    source: string
  }
  markdownUrl?: string
  previousPage?: {
    href: string
    title: string
  }
  nextPage?: {
    href: string
    title: string
  }
  labels: {
    copyMarkdown: string
    openIn: string
    openInMarkdown: string
    openInChatGPT: string
    openInClaude: string
    openInCursor: string
    assistantPrompt: string
    pagination: string
  }
}

const {
  class: className,
  title,
  description,
  copyButton,
  markdownUrl,
  previousPage,
  nextPage,
  labels,
  ...props
} = Astro.props
const showCopyButton = Boolean(copyButton)
const showOpenButton = Boolean(markdownUrl)
const showPagination = Boolean(previousPage || nextPage)
const openLinks = markdownUrl
  ? [
      {
        label: labels.openInMarkdown,
        href: markdownUrl,
        icon: 'markdown',
      },
      {
        label: labels.openInChatGPT,
        href: `https://chatgpt.com/?hints=search&q=${encodeURIComponent(labels.assistantPrompt)}`,
        icon: 'chatgpt',
      },
      {
        label: labels.openInClaude,
        href: `https://claude.ai/new?q=${encodeURIComponent(labels.assistantPrompt)}`,
        icon: 'claude',
      },
      {
        label: labels.openInCursor,
        href: `https://cursor.com/link/prompt?text=${encodeURIComponent(labels.assistantPrompt)}`,
        icon: 'cursor',
      },
    ]
  : []
---

<SectionContainer
  data-slot="blocks-page"
  class={cn('flex flex-col gap-10 pt-10 pb-10 sm:pt-12 sm:pb-12', className)}
  {...props}
>
  <div class="mx-auto flex w-full max-w-[84rem] flex-col gap-10">
    <header class="flex flex-col gap-4 border-b pb-8 sm:flex-row sm:items-start sm:justify-between">
      <div class="flex max-w-3xl min-w-0 flex-1 flex-col gap-2">
        <TypographyH1 class="text-foreground text-left text-3xl tracking-tight sm:text-4xl">
          {title}
        </TypographyH1>
        <TypographyLead class="max-w-2xl text-base leading-7">
          {description}
        </TypographyLead>
      </div>
      <div class="flex shrink-0 items-center gap-2 self-start">
        {showCopyButton && <Button
          id={copyButton?.id}
          type="button"
          variant="outline"
          size="xs"
          data-source={copyButton?.source}
          data-blocks-copy
          aria-label={labels.copyMarkdown}
        >
          <Copy class="blocks-copy-icon size-3.5" />
          <Check class="blocks-check-icon hidden size-3.5" />
          <span>{labels.copyMarkdown}</span>
        </Button>}
        {showOpenButton && <DropdownMenu>
          <DropdownMenuTrigger class={buttonVariants({ variant: 'outline', size: 'xs' })}>
            <span>{labels.openIn}</span>
            <ChevronDown class="size-3.5 opacity-70" />
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end" sideOffset={6} class="w-56">
            <DropdownMenuGroup>
              {openLinks.map((link) => <DropdownMenuItem href={link.href} target="_blank" rel="noreferrer noopener">
                {link.icon === 'markdown' && <Markdown class="size-4" fill="currentColor" aria-hidden="true" />}
                {link.icon === 'chatgpt' && <svg
                  role="img"
                  viewBox="0 0 24 24"
                  fill="currentColor"
                  class="size-4"
                  aria-hidden="true"
                >
                  <path
                    d="M22.282 9.821a5.985 5.985 0 0 0-.516-4.91 6.046 6.046 0 0 0-6.51-2.9A6.065 6.065 0 0 0 4.981 4.182a5.985 5.985 0 0 0-3.998 2.9 6.046 6.046 0 0 0 .743 7.097 5.98 5.98 0 0 0 .511 4.91 6.051 6.051 0 0 0 6.515 2.9A5.985 5.985 0 0 0 13.26 24a6.056 6.056 0 0 0 5.772-4.206 5.989 5.989 0 0 0 3.998-2.9 6.056 6.056 0 0 0-.748-7.073ZM13.26 22.43a4.476 4.476 0 0 1-2.876-1.04l.142-.081 4.778-2.758a.795.795 0 0 0 .393-.681v-6.737l2.02 1.169a.071.071 0 0 1 .038.052v5.583a4.504 4.504 0 0 1-4.495 4.494Zm-9.66-4.125a4.471 4.471 0 0 1-.535-3.014l.142.085 4.783 2.758a.771.771 0 0 0 .781 0l5.843-3.368v2.332a.08.08 0 0 1-.034.062L9.74 19.95a4.499 4.499 0 0 1-6.14-1.646ZM2.34 7.896a4.485 4.485 0 0 1 2.366-1.973V11.6a.766.766 0 0 0 .388.677l5.814 3.354-2.02 1.169a.076.076 0 0 1-.071 0l-4.83-2.787A4.504 4.504 0 0 1 2.34 7.872Zm16.596 3.856-5.833-3.388L15.12 7.2a.076.076 0 0 1 .071 0l4.83 2.791a4.494 4.494 0 0 1-.676 8.104v-5.677a.79.79 0 0 0-.407-.667Zm2.011-3.024-.142-.085-4.774-2.782a.776.776 0 0 0-.785 0L9.409 9.23V6.897a.066.066 0 0 1 .028-.061l4.83-2.787a4.499 4.499 0 0 1 6.68 4.66ZM8.307 12.863l-2.02-1.164a.08.08 0 0 1-.038-.057V6.074a4.499 4.499 0 0 1 7.376-3.453l-.142.08-4.778 2.758a.795.795 0 0 0-.393.681Zm1.097-2.365 2.602-1.5 2.607 1.5v2.999l-2.597 1.5-2.607-1.5Z"
                  />
                </svg>}
                {link.icon === 'claude' && <Claude class="size-4" fill="currentColor" aria-hidden="true" />}
                {link.icon === 'cursor' && <Cursor class="size-4" fill="currentColor" aria-hidden="true" />}
                <span>{link.label}</span>
                <ExternalLink class="text-muted-foreground ml-auto size-3.5" />
              </DropdownMenuItem>)}
            </DropdownMenuGroup>
          </DropdownMenuContent>
        </DropdownMenu>}
      </div>
    </header>

    <Typography as="article" class="w-full max-w-none">
      <slot />
    </Typography>

    {showPagination && <nav class="flex items-center justify-between gap-3" aria-label={labels.pagination}>
      {previousPage ? (
        <Button
          as="a"
          href={previousPage.href}
          variant="outline"
          class="h-auto min-w-0 items-center justify-start gap-2 px-3 py-2 whitespace-normal"
        >
          <ArrowLeft class="size-4" />
          <span class="truncate text-sm font-medium">
            {previousPage.title}
          </span>
        </Button>
      ) : (
        <div aria-hidden="true" />
      )}

      {nextPage ? (
        <Button
          as="a"
          href={nextPage.href}
          variant="outline"
          class="h-auto min-w-0 items-center justify-end gap-2 px-3 py-2 text-right whitespace-normal"
        >
          <span class="truncate text-sm font-medium">{nextPage.title}</span>
          <ArrowRight class="size-4" />
        </Button>
      ) : (
        <div aria-hidden="true" />
      )}
    </nav>}
  </div>
</SectionContainer>

<script>
  document.addEventListener('click', async (event) => {
    if (!(event.target instanceof Element)) return
    const button = event.target.closest('[data-blocks-copy]')
    if (!(button instanceof HTMLButtonElement)) return

    const source = button.dataset.source
    if (!source) return

    try {
      await navigator.clipboard.writeText(source)
      button.querySelector('.blocks-copy-icon')?.classList.add('hidden')
      button.querySelector('.blocks-check-icon')?.classList.remove('hidden')

      window.setTimeout(() => {
        button.querySelector('.blocks-copy-icon')?.classList.remove('hidden')
        button.querySelector('.blocks-check-icon')?.classList.add('hidden')
      }, 1200)
    } catch {
      // Keep the copy state unchanged so the action can be retried.
    }
  })
</script>

`````
