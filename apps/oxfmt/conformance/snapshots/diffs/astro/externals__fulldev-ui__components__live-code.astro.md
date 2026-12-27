# externals/fulldev-ui/components/live-code.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -49,21 +49,23 @@
       <StyleSelect />
     </div>
 
     <div class="flex min-w-0 flex-col gap-3 sm:max-w-xl sm:flex-1 sm:flex-row sm:items-center sm:justify-end sm:gap-6">
-      {installCommand && <Button
-        id={installButtonId}
-        type="button"
-        variant="outline"
-        size="sm"
-        class="max-w-full shrink-0 self-start font-mono text-xs sm:self-center sm:whitespace-nowrap"
-        data-source={installCommand}
-        aria-label={`Copy install command: ${installCommand}`}
-      >
-        <Copy data-copy-icon class="live-code-copy-icon size-4" />
-        <Check data-check-icon class="live-code-check-icon hidden size-4" />
-        <span class="min-w-0 truncate">{installCommand}</span>
-      </Button>}
+      {installCommand && (
+        <Button
+          id={installButtonId}
+          type="button"
+          variant="outline"
+          size="sm"
+          class="max-w-full shrink-0 self-start font-mono text-xs sm:self-center sm:whitespace-nowrap"
+          data-source={installCommand}
+          aria-label={`Copy install command: ${installCommand}`}
+        >
+          <Copy data-copy-icon class="live-code-copy-icon size-4" />
+          <Check data-check-icon class="live-code-check-icon hidden size-4" />
+          <span class="min-w-0 truncate">{installCommand}</span>
+        </Button>
+      )}
     </div>
   </div>
 
   <TabsContent value="preview" class="mt-0 w-full">

`````

### Actual (oxfmt)

`````astro
---
import Check from '@lucide/astro/icons/check'
import Copy from '@lucide/astro/icons/copy'

import { Button } from '@/components/ui/button'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import StylePreview from '@/components/style-preview.astro'
import StyleSelect from '@/components/style-select.astro'

type ComponentProps = {
  name?: string
}

type Props = {
  filename?: string
  lang?: string
  componentProps?: ComponentProps
}

const { componentProps = {} } = Astro.props
const componentSlug = componentProps.name
  ?.trim()
  .replace(/([a-z0-9])([A-Z])/g, '$1-$2')
  .replace(/[\s_]+/g, '-')
  .replace(/[^a-zA-Z0-9-]/g, '')
  .replace(/-+/g, '-')
  .toLowerCase()
const blockSlugs = new Set(
  Object.keys(import.meta.glob('/src/components/blocks/*.astro')).map((path) =>
    path.replace(/^.*\//, '').replace(/\.astro$/, ''),
  ),
)
const isBlockPreview = componentSlug ? blockSlugs.has(componentSlug) : false
const isTypographyPreview = componentSlug === 'typography'
const installCommand = componentSlug ? `npx shadcn@latest add @fulldev/${componentSlug}` : undefined
const installButtonId = installCommand ? `live-code-copy-install-${crypto.randomUUID()}` : undefined
---

<Tabs defaultValue="preview" class="live-code-layout w-full gap-3">
  <div data-not-typeset class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
    <div class="flex items-center gap-3">
      <TabsList class="justify-start self-start">
        <TabsTrigger value="preview" class="flex-none">
          {' '}
          Preview{' '}
        </TabsTrigger>
        <TabsTrigger value="code" class="flex-none"> Code </TabsTrigger>
      </TabsList>
      <StyleSelect />
    </div>

    <div class="flex min-w-0 flex-col gap-3 sm:max-w-xl sm:flex-1 sm:flex-row sm:items-center sm:justify-end sm:gap-6">
      {installCommand && (
        <Button
          id={installButtonId}
          type="button"
          variant="outline"
          size="sm"
          class="max-w-full shrink-0 self-start font-mono text-xs sm:self-center sm:whitespace-nowrap"
          data-source={installCommand}
          aria-label={`Copy install command: ${installCommand}`}
        >
          <Copy data-copy-icon class="live-code-copy-icon size-4" />
          <Check data-check-icon class="live-code-check-icon hidden size-4" />
          <span class="min-w-0 truncate">{installCommand}</span>
        </Button>
      )}
    </div>
  </div>

  <TabsContent value="preview" class="mt-0 w-full">
    <div
      class:list={[
        'border-border bg-background w-full overflow-hidden border',
        isBlockPreview ? 'rounded-lg' : 'flex min-h-64 items-center justify-center rounded-xl p-10',
      ]}
    >
      <StylePreview
        data-not-typeset={isTypographyPreview ? undefined : ''}
        class:list={[
          isBlockPreview ? 'bg-background w-full' : 'flex w-full flex-wrap items-center justify-center gap-3',
        ]}
      >
        <slot name="example" />
      </StylePreview>
    </div>
  </TabsContent>

  <TabsContent value="code" class="mt-0 w-full" data-not-typeset hidden>
    <div
      data-slot="live-code-panel"
      class="border-border bg-muted/60 [&_.live-code-source]:bg-background/40 w-full overflow-hidden rounded-xl border [&_.live-code-source]:rounded-lg [&_pre.astro-code]:m-0 [&_pre.astro-code]:rounded-none [&_pre.astro-code]:border-0 [&_pre.astro-code]:!bg-transparent [&_pre.astro-code]:p-4 dark:[&_pre.astro-code]:!text-[var(--shiki-dark,var(--foreground))] [&_pre.astro-code_code]:!text-[var(--shiki-light,var(--foreground))] dark:[&_pre.astro-code_code]:!text-[var(--shiki-dark,var(--foreground))] dark:[&_pre.astro-code_span[style*='--shiki-dark']]:[font-weight:var(--shiki-dark-font-weight,inherit)] dark:[&_pre.astro-code_span[style*='--shiki-dark']]:!text-[var(--shiki-dark)] dark:[&_pre.astro-code_span[style*='--shiki-dark']]:[font-style:var(--shiki-dark-font-style,inherit)] dark:[&_pre.astro-code_span[style*='--shiki-dark']]:[text-decoration:var(--shiki-dark-text-decoration,inherit)]"
    >
      <div class="relative">
        <Button
          type="button"
          variant="outline"
          size="icon-sm"
          class="bg-background absolute top-3 right-3 z-10"
          data-slot="live-code-copy-source"
          aria-label="Copy code example"
        >
          <Copy data-copy-icon class="live-code-source-copy-icon size-4" />
          <Check data-check-icon class="live-code-source-check-icon hidden size-4" />
        </Button>

        <slot name="code" />
      </div>
    </div>
  </TabsContent>
</Tabs>

<script>
  document.addEventListener('click', async (event) => {
    if (!(event.target instanceof Element)) return
    const button = event.target.closest("[id^='live-code-copy-install-'], [data-slot='live-code-copy-source']")
    if (!(button instanceof HTMLButtonElement)) return
    const source =
      button.dataset.source ??
      button.closest("[data-slot='live-code-panel']")?.querySelector('pre')?.textContent?.replace(/\n$/, '')
    try {
      await navigator.clipboard.writeText(source ?? '')
      button.querySelector('[data-copy-icon]')?.classList.add('hidden')
      button.querySelector('[data-check-icon]')?.classList.remove('hidden')
      setTimeout(() => {
        button.querySelector('[data-copy-icon]')?.classList.remove('hidden')
        button.querySelector('[data-check-icon]')?.classList.add('hidden')
      }, 1200)
    } catch {
      // Keep the copy action available for retry.
    }
  })
</script>

`````

### Expected (prettier)

`````astro
---
import Check from '@lucide/astro/icons/check'
import Copy from '@lucide/astro/icons/copy'

import { Button } from '@/components/ui/button'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import StylePreview from '@/components/style-preview.astro'
import StyleSelect from '@/components/style-select.astro'

type ComponentProps = {
  name?: string
}

type Props = {
  filename?: string
  lang?: string
  componentProps?: ComponentProps
}

const { componentProps = {} } = Astro.props
const componentSlug = componentProps.name
  ?.trim()
  .replace(/([a-z0-9])([A-Z])/g, '$1-$2')
  .replace(/[\s_]+/g, '-')
  .replace(/[^a-zA-Z0-9-]/g, '')
  .replace(/-+/g, '-')
  .toLowerCase()
const blockSlugs = new Set(
  Object.keys(import.meta.glob('/src/components/blocks/*.astro')).map((path) =>
    path.replace(/^.*\//, '').replace(/\.astro$/, ''),
  ),
)
const isBlockPreview = componentSlug ? blockSlugs.has(componentSlug) : false
const isTypographyPreview = componentSlug === 'typography'
const installCommand = componentSlug ? `npx shadcn@latest add @fulldev/${componentSlug}` : undefined
const installButtonId = installCommand ? `live-code-copy-install-${crypto.randomUUID()}` : undefined
---

<Tabs defaultValue="preview" class="live-code-layout w-full gap-3">
  <div data-not-typeset class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
    <div class="flex items-center gap-3">
      <TabsList class="justify-start self-start">
        <TabsTrigger value="preview" class="flex-none">
          {' '}
          Preview{' '}
        </TabsTrigger>
        <TabsTrigger value="code" class="flex-none"> Code </TabsTrigger>
      </TabsList>
      <StyleSelect />
    </div>

    <div class="flex min-w-0 flex-col gap-3 sm:max-w-xl sm:flex-1 sm:flex-row sm:items-center sm:justify-end sm:gap-6">
      {installCommand && <Button
        id={installButtonId}
        type="button"
        variant="outline"
        size="sm"
        class="max-w-full shrink-0 self-start font-mono text-xs sm:self-center sm:whitespace-nowrap"
        data-source={installCommand}
        aria-label={`Copy install command: ${installCommand}`}
      >
        <Copy data-copy-icon class="live-code-copy-icon size-4" />
        <Check data-check-icon class="live-code-check-icon hidden size-4" />
        <span class="min-w-0 truncate">{installCommand}</span>
      </Button>}
    </div>
  </div>

  <TabsContent value="preview" class="mt-0 w-full">
    <div
      class:list={[
        'border-border bg-background w-full overflow-hidden border',
        isBlockPreview ? 'rounded-lg' : 'flex min-h-64 items-center justify-center rounded-xl p-10',
      ]}
    >
      <StylePreview
        data-not-typeset={isTypographyPreview ? undefined : ''}
        class:list={[
          isBlockPreview ? 'bg-background w-full' : 'flex w-full flex-wrap items-center justify-center gap-3',
        ]}
      >
        <slot name="example" />
      </StylePreview>
    </div>
  </TabsContent>

  <TabsContent value="code" class="mt-0 w-full" data-not-typeset hidden>
    <div
      data-slot="live-code-panel"
      class="border-border bg-muted/60 [&_.live-code-source]:bg-background/40 w-full overflow-hidden rounded-xl border [&_.live-code-source]:rounded-lg [&_pre.astro-code]:m-0 [&_pre.astro-code]:rounded-none [&_pre.astro-code]:border-0 [&_pre.astro-code]:!bg-transparent [&_pre.astro-code]:p-4 dark:[&_pre.astro-code]:!text-[var(--shiki-dark,var(--foreground))] [&_pre.astro-code_code]:!text-[var(--shiki-light,var(--foreground))] dark:[&_pre.astro-code_code]:!text-[var(--shiki-dark,var(--foreground))] dark:[&_pre.astro-code_span[style*='--shiki-dark']]:[font-weight:var(--shiki-dark-font-weight,inherit)] dark:[&_pre.astro-code_span[style*='--shiki-dark']]:!text-[var(--shiki-dark)] dark:[&_pre.astro-code_span[style*='--shiki-dark']]:[font-style:var(--shiki-dark-font-style,inherit)] dark:[&_pre.astro-code_span[style*='--shiki-dark']]:[text-decoration:var(--shiki-dark-text-decoration,inherit)]"
    >
      <div class="relative">
        <Button
          type="button"
          variant="outline"
          size="icon-sm"
          class="bg-background absolute top-3 right-3 z-10"
          data-slot="live-code-copy-source"
          aria-label="Copy code example"
        >
          <Copy data-copy-icon class="live-code-source-copy-icon size-4" />
          <Check data-check-icon class="live-code-source-check-icon hidden size-4" />
        </Button>

        <slot name="code" />
      </div>
    </div>
  </TabsContent>
</Tabs>

<script>
  document.addEventListener('click', async (event) => {
    if (!(event.target instanceof Element)) return
    const button = event.target.closest("[id^='live-code-copy-install-'], [data-slot='live-code-copy-source']")
    if (!(button instanceof HTMLButtonElement)) return
    const source =
      button.dataset.source ??
      button.closest("[data-slot='live-code-panel']")?.querySelector('pre')?.textContent?.replace(/\n$/, '')
    try {
      await navigator.clipboard.writeText(source ?? '')
      button.querySelector('[data-copy-icon]')?.classList.add('hidden')
      button.querySelector('[data-check-icon]')?.classList.remove('hidden')
      setTimeout(() => {
        button.querySelector('[data-copy-icon]')?.classList.remove('hidden')
        button.querySelector('[data-check-icon]')?.classList.add('hidden')
      }, 1200)
    } catch {
      // Keep the copy action available for retry.
    }
  })
</script>

`````
