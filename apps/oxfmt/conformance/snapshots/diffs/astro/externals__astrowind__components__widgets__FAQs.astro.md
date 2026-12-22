# externals/astrowind/components/widgets/FAQs.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -30,26 +30,30 @@
 
 <WidgetWrapper {id} {isDark} containerClass={`max-w-7xl mx-auto ${classes?.container ?? ''}`} {bg}>
   <Headline {title} {subtitle} {tagline} />
 
-  {items.length > 0 && <div class:list={['grid mx-auto gap-y-8 md:gap-y-12 gap-8', columnsClass]}>
-    {items.map(({ title: itemTitle, description, icon, callToAction }) => <div
-      class="intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade"
-    >
-      <div class="flex flex-row max-w-none">
-        <div class="flex justify-center">
-          <Icon
-            name={icon || 'tabler:chevron-right'}
-            class="flex-shrink-0 mt-1 w-6 h-6 text-primary mr-2 rtl:mr-0 rtl:ml-2"
-          />
+  {items.length > 0 && (
+    <div class:list={['grid mx-auto gap-y-8 md:gap-y-12 gap-8', columnsClass]}>
+      {items.map(({ title: itemTitle, description, icon, callToAction }) => (
+        <div class="intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade">
+          <div class="flex flex-row max-w-none">
+            <div class="flex justify-center">
+              <Icon
+                name={icon || 'tabler:chevron-right'}
+                class="flex-shrink-0 mt-1 w-6 h-6 text-primary mr-2 rtl:mr-0 rtl:ml-2"
+              />
+            </div>
+            <div class="mt-0.5">
+              {itemTitle && <h3 class="text-xl font-bold">{itemTitle}</h3>}
+              {description && <p class:list={[{ 'mt-3': itemTitle }, 'text-muted']} set:html={description} />}
+              {callToAction && (
+                <div class:list={[{ 'mt-3': itemTitle || description }]}>
+                  <Button variant="link" {...callToAction} />
+                </div>
+              )}
+            </div>
+          </div>
         </div>
-        <div class="mt-0.5">
-          {itemTitle && <h3 class="text-xl font-bold">{itemTitle}</h3>}
-          {description && <p class:list={[{ 'mt-3': itemTitle }, 'text-muted']} set:html={description} />}
-          {callToAction && <div class:list={[{ 'mt-3': itemTitle || description }]}>
-            <Button variant="link" {...callToAction} />
-          </div>}
-        </div>
-      </div>
-    </div>)}
-  </div>}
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
import type { Faqs as Props } from '~/types'

const {
  title = '',
  subtitle = '',
  tagline = '',
  items = [],
  columns = 2,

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
        : 'max-w-4xl'
---

<WidgetWrapper {id} {isDark} containerClass={`max-w-7xl mx-auto ${classes?.container ?? ''}`} {bg}>
  <Headline {title} {subtitle} {tagline} />

  {items.length > 0 && (
    <div class:list={['grid mx-auto gap-y-8 md:gap-y-12 gap-8', columnsClass]}>
      {items.map(({ title: itemTitle, description, icon, callToAction }) => (
        <div class="intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade">
          <div class="flex flex-row max-w-none">
            <div class="flex justify-center">
              <Icon
                name={icon || 'tabler:chevron-right'}
                class="flex-shrink-0 mt-1 w-6 h-6 text-primary mr-2 rtl:mr-0 rtl:ml-2"
              />
            </div>
            <div class="mt-0.5">
              {itemTitle && <h3 class="text-xl font-bold">{itemTitle}</h3>}
              {description && <p class:list={[{ 'mt-3': itemTitle }, 'text-muted']} set:html={description} />}
              {callToAction && (
                <div class:list={[{ 'mt-3': itemTitle || description }]}>
                  <Button variant="link" {...callToAction} />
                </div>
              )}
            </div>
          </div>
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
import type { Faqs as Props } from '~/types'

const {
  title = '',
  subtitle = '',
  tagline = '',
  items = [],
  columns = 2,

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
        : 'max-w-4xl'
---

<WidgetWrapper {id} {isDark} containerClass={`max-w-7xl mx-auto ${classes?.container ?? ''}`} {bg}>
  <Headline {title} {subtitle} {tagline} />

  {items.length > 0 && <div class:list={['grid mx-auto gap-y-8 md:gap-y-12 gap-8', columnsClass]}>
    {items.map(({ title: itemTitle, description, icon, callToAction }) => <div
      class="intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade"
    >
      <div class="flex flex-row max-w-none">
        <div class="flex justify-center">
          <Icon
            name={icon || 'tabler:chevron-right'}
            class="flex-shrink-0 mt-1 w-6 h-6 text-primary mr-2 rtl:mr-0 rtl:ml-2"
          />
        </div>
        <div class="mt-0.5">
          {itemTitle && <h3 class="text-xl font-bold">{itemTitle}</h3>}
          {description && <p class:list={[{ 'mt-3': itemTitle }, 'text-muted']} set:html={description} />}
          {callToAction && <div class:list={[{ 'mt-3': itemTitle || description }]}>
            <Button variant="link" {...callToAction} />
          </div>}
        </div>
      </div>
    </div>)}
  </div>}
</WidgetWrapper>

`````
