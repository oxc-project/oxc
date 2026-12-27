# externals/astrowind/components/widgets/Features2.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -31,17 +31,23 @@
 
 <WidgetWrapper {id} {isDark} containerClass={`max-w-7xl mx-auto ${classes?.container ?? ''}`} {bg}>
   <Headline {title} {subtitle} {tagline} classes={classes?.headline as Record<string, string>} />
 
-  {items.length > 0 && <div class:list={['grid gap-4 md:gap-6 gap-x-12', columnsClass]}>
-    {items.map(({ title: itemTitle, description, icon, callToAction }) => <div
-      class="relative flex flex-col rounded-lg shadow-[0_4px_30px_rgba(0,0,0,0.1)] dark:shadow-[0_4px_30px_rgba(0,0,0,0.1)] backdrop-blur border border-[#ffffff29] bg-white dark:bg-slate-900 p-6 intersect-once intersect-quarter intersect-no-queue motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade"
-    >
-      {(icon || defaultIcon) && <Icon name={icon || defaultIcon} class="mb-6 w-12 h-12 text-primary" />}
-      <div class="text-xl font-bold">{itemTitle}</div>
-      {description && <p class="text-muted mt-2" set:html={description} />}
-      {callToAction && <div class="mt-2">
-        <Button {...callToAction} />
-      </div>}
-    </div>)}
-  </div>}
+  {items.length > 0 && (
+    <div class:list={['grid gap-4 md:gap-6 gap-x-12', columnsClass]}>
+      {items.map(({ title: itemTitle, description, icon, callToAction }) => (
+        <div
+          class="relative flex flex-col rounded-lg shadow-[0_4px_30px_rgba(0,0,0,0.1)] dark:shadow-[0_4px_30px_rgba(0,0,0,0.1)] backdrop-blur border border-[#ffffff29] bg-white dark:bg-slate-900 p-6 intersect-once intersect-quarter intersect-no-queue motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade"
+        >
+          {(icon || defaultIcon) && <Icon name={icon || defaultIcon} class="mb-6 w-12 h-12 text-primary" />}
+          <div class="text-xl font-bold">{itemTitle}</div>
+          {description && <p class="text-muted mt-2" set:html={description} />}
+          {callToAction && (
+            <div class="mt-2">
+              <Button {...callToAction} />
+            </div>
+          )}
+        </div>
+      ))}
+    </div>
+  )}
 </WidgetWrapper>

`````

### Actual (oxfmt)

`````astro
---
import { Icon } from 'astro-icon/components'
import Button from '~/components/ui/Button.astro'
import Headline from '~/components/ui/Headline.astro'
import WidgetWrapper from '~/components/ui/WidgetWrapper.astro'
import type { Features as Props } from '~/types'

const {
  title = await Astro.slots.render('title'),
  subtitle = await Astro.slots.render('subtitle'),
  tagline = await Astro.slots.render('tagline'),
  items = [],
  columns = 3,
  defaultIcon,

  id,
  isDark = false,
  classes = {},
  bg = await Astro.slots.render('bg'),
} = Astro.props

const columnsClass =
  columns === 4
    ? 'lg:grid-cols-4 md:grid-cols-3 sm:grid-cols-2'
    : columns === 3
      ? 'lg:grid-cols-3 sm:grid-cols-2'
      : columns === 2
        ? 'sm:grid-cols-2'
        : ''
---

<WidgetWrapper {id} {isDark} containerClass={`max-w-7xl mx-auto ${classes?.container ?? ''}`} {bg}>
  <Headline {title} {subtitle} {tagline} classes={classes?.headline as Record<string, string>} />

  {items.length > 0 && (
    <div class:list={['grid gap-4 md:gap-6 gap-x-12', columnsClass]}>
      {items.map(({ title: itemTitle, description, icon, callToAction }) => (
        <div
          class="relative flex flex-col rounded-lg shadow-[0_4px_30px_rgba(0,0,0,0.1)] dark:shadow-[0_4px_30px_rgba(0,0,0,0.1)] backdrop-blur border border-[#ffffff29] bg-white dark:bg-slate-900 p-6 intersect-once intersect-quarter intersect-no-queue motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade"
        >
          {(icon || defaultIcon) && <Icon name={icon || defaultIcon} class="mb-6 w-12 h-12 text-primary" />}
          <div class="text-xl font-bold">{itemTitle}</div>
          {description && <p class="text-muted mt-2" set:html={description} />}
          {callToAction && (
            <div class="mt-2">
              <Button {...callToAction} />
            </div>
          )}
        </div>
      ))}
    </div>
  )}
</WidgetWrapper>

`````

### Expected (prettier)

`````astro
---
import { Icon } from 'astro-icon/components'
import Button from '~/components/ui/Button.astro'
import Headline from '~/components/ui/Headline.astro'
import WidgetWrapper from '~/components/ui/WidgetWrapper.astro'
import type { Features as Props } from '~/types'

const {
  title = await Astro.slots.render('title'),
  subtitle = await Astro.slots.render('subtitle'),
  tagline = await Astro.slots.render('tagline'),
  items = [],
  columns = 3,
  defaultIcon,

  id,
  isDark = false,
  classes = {},
  bg = await Astro.slots.render('bg'),
} = Astro.props

const columnsClass =
  columns === 4
    ? 'lg:grid-cols-4 md:grid-cols-3 sm:grid-cols-2'
    : columns === 3
      ? 'lg:grid-cols-3 sm:grid-cols-2'
      : columns === 2
        ? 'sm:grid-cols-2'
        : ''
---

<WidgetWrapper {id} {isDark} containerClass={`max-w-7xl mx-auto ${classes?.container ?? ''}`} {bg}>
  <Headline {title} {subtitle} {tagline} classes={classes?.headline as Record<string, string>} />

  {items.length > 0 && <div class:list={['grid gap-4 md:gap-6 gap-x-12', columnsClass]}>
    {items.map(({ title: itemTitle, description, icon, callToAction }) => <div
      class="relative flex flex-col rounded-lg shadow-[0_4px_30px_rgba(0,0,0,0.1)] dark:shadow-[0_4px_30px_rgba(0,0,0,0.1)] backdrop-blur border border-[#ffffff29] bg-white dark:bg-slate-900 p-6 intersect-once intersect-quarter intersect-no-queue motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade"
    >
      {(icon || defaultIcon) && <Icon name={icon || defaultIcon} class="mb-6 w-12 h-12 text-primary" />}
      <div class="text-xl font-bold">{itemTitle}</div>
      {description && <p class="text-muted mt-2" set:html={description} />}
      {callToAction && <div class="mt-2">
        <Button {...callToAction} />
      </div>}
    </div>)}
  </div>}
</WidgetWrapper>

`````
