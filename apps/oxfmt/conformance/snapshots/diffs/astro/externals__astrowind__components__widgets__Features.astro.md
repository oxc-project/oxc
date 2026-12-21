# externals/astrowind/components/widgets/Features.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -31,26 +31,32 @@
 
 <WidgetWrapper {id} {isDark} containerClass={`max-w-5xl ${classes?.container ?? ''}`} {bg}>
   <Headline {title} {subtitle} {tagline} classes={classes?.headline as Record<string, string>} />
 
-  {items.length > 0 && <div class:list={['grid mx-auto gap-8 md:gap-y-12', columnsClass]}>
-    {items.map(({ title: itemTitle, description, icon, callToAction }) => <div
-      class="intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade"
-    >
-      <div class="flex flex-row max-w-md">
-        {(icon || defaultIcon) && <div class="flex justify-center">
-          <Icon
-            name={icon || defaultIcon}
-            class="w-7 h-7 mr-2 rtl:mr-0 rtl:ml-2 text-white bg-primary rounded-full md:w-12 md:h-12 md:p-3 p-2 mr-4 rtl:ml-4 rtl:mr-0"
-          />
-        </div>}
-        <div class="mt-0.5">
-          {itemTitle && <h3 class="text-xl md:text-[1.3rem] font-bold">{itemTitle}</h3>}
-          {description && <p class:list={[{ 'mt-3': itemTitle }, 'text-muted']} set:html={description} />}
-          {callToAction && <div class:list={[{ 'mt-3': itemTitle || description }]}>
-            <Button variant="link" {...callToAction} />
-          </div>}
+  {items.length > 0 && (
+    <div class:list={['grid mx-auto gap-8 md:gap-y-12', columnsClass]}>
+      {items.map(({ title: itemTitle, description, icon, callToAction }) => (
+        <div class="intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade">
+          <div class="flex flex-row max-w-md">
+            {(icon || defaultIcon) && (
+              <div class="flex justify-center">
+                <Icon
+                  name={icon || defaultIcon}
+                  class="w-7 h-7 mr-2 rtl:mr-0 rtl:ml-2 text-white bg-primary rounded-full md:w-12 md:h-12 md:p-3 p-2 mr-4 rtl:ml-4 rtl:mr-0"
+                />
+              </div>
+            )}
+            <div class="mt-0.5">
+              {itemTitle && <h3 class="text-xl md:text-[1.3rem] font-bold">{itemTitle}</h3>}
+              {description && <p class:list={[{ 'mt-3': itemTitle }, 'text-muted']} set:html={description} />}
+              {callToAction && (
+                <div class:list={[{ 'mt-3': itemTitle || description }]}>
+                  <Button variant="link" {...callToAction} />
+                </div>
+              )}
+            </div>
+          </div>
         </div>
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
import type { Features as Props } from '~/types'

const {
  title = await Astro.slots.render('title'),
  subtitle = await Astro.slots.render('subtitle'),
  tagline = await Astro.slots.render('tagline'),
  items = [],
  columns = 2,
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

<WidgetWrapper {id} {isDark} containerClass={`max-w-5xl ${classes?.container ?? ''}`} {bg}>
  <Headline {title} {subtitle} {tagline} classes={classes?.headline as Record<string, string>} />

  {items.length > 0 && (
    <div class:list={['grid mx-auto gap-8 md:gap-y-12', columnsClass]}>
      {items.map(({ title: itemTitle, description, icon, callToAction }) => (
        <div class="intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade">
          <div class="flex flex-row max-w-md">
            {(icon || defaultIcon) && (
              <div class="flex justify-center">
                <Icon
                  name={icon || defaultIcon}
                  class="w-7 h-7 mr-2 rtl:mr-0 rtl:ml-2 text-white bg-primary rounded-full md:w-12 md:h-12 md:p-3 p-2 mr-4 rtl:ml-4 rtl:mr-0"
                />
              </div>
            )}
            <div class="mt-0.5">
              {itemTitle && <h3 class="text-xl md:text-[1.3rem] font-bold">{itemTitle}</h3>}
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
import type { Features as Props } from '~/types'

const {
  title = await Astro.slots.render('title'),
  subtitle = await Astro.slots.render('subtitle'),
  tagline = await Astro.slots.render('tagline'),
  items = [],
  columns = 2,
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

<WidgetWrapper {id} {isDark} containerClass={`max-w-5xl ${classes?.container ?? ''}`} {bg}>
  <Headline {title} {subtitle} {tagline} classes={classes?.headline as Record<string, string>} />

  {items.length > 0 && <div class:list={['grid mx-auto gap-8 md:gap-y-12', columnsClass]}>
    {items.map(({ title: itemTitle, description, icon, callToAction }) => <div
      class="intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade"
    >
      <div class="flex flex-row max-w-md">
        {(icon || defaultIcon) && <div class="flex justify-center">
          <Icon
            name={icon || defaultIcon}
            class="w-7 h-7 mr-2 rtl:mr-0 rtl:ml-2 text-white bg-primary rounded-full md:w-12 md:h-12 md:p-3 p-2 mr-4 rtl:ml-4 rtl:mr-0"
          />
        </div>}
        <div class="mt-0.5">
          {itemTitle && <h3 class="text-xl md:text-[1.3rem] font-bold">{itemTitle}</h3>}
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
