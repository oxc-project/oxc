# externals/astrowind/components/widgets/Stats.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -20,23 +20,27 @@
 <WidgetWrapper {id} {isDark} containerClass={`max-w-6xl mx-auto ${classes?.container ?? ''}`} {bg}>
   <Headline {title} {subtitle} {tagline} />
   <div class="flex flex-wrap justify-center -m-4 text-center">
     {stats &&
-      stats.map(({ amount, title, icon }) => <div
-        class="p-4 md:w-1/4 sm:w-1/2 w-full min-w-[220px] text-center md:border-r md:border-gray-200 md:last:border-none dark:md:border-slate-500 intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade intersect-quarter"
-      >
-        {icon && <div class="flex items-center justify-center mx-auto mb-4 text-primary">
-          <Icon name={icon} class="w-10 h-10" />
-        </div>}
-        {amount && <div
-          class="font-heading text-primary text-[2.6rem] font-bold dark:text-white lg:text-5xl xl:text-6xl"
+      stats.map(({ amount, title, icon }) => (
+        <div
+          class="p-4 md:w-1/4 sm:w-1/2 w-full min-w-[220px] text-center md:border-r md:border-gray-200 md:last:border-none dark:md:border-slate-500 intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade intersect-quarter"
         >
-          {amount}
-        </div>}
-        {title && <div
-          class="text-sm font-medium uppercase tracking-widest text-gray-800 dark:text-slate-400 lg:text-base"
-        >
-          {title}
-        </div>}
-      </div>)}
+          {icon && (
+            <div class="flex items-center justify-center mx-auto mb-4 text-primary">
+              <Icon name={icon} class="w-10 h-10" />
+            </div>
+          )}
+          {amount && (
+            <div class="font-heading text-primary text-[2.6rem] font-bold dark:text-white lg:text-5xl xl:text-6xl">
+              {amount}
+            </div>
+          )}
+          {title && (
+            <div class="text-sm font-medium uppercase tracking-widest text-gray-800 dark:text-slate-400 lg:text-base">
+              {title}
+            </div>
+          )}
+        </div>
+      ))}
   </div>
 </WidgetWrapper>

`````

### Actual (oxfmt)

`````astro
---
import type { Stats as Props } from '~/types'
import WidgetWrapper from '~/components/ui/WidgetWrapper.astro'
import Headline from '~/components/ui/Headline.astro'
import { Icon } from 'astro-icon/components'

const {
  title = await Astro.slots.render('title'),
  subtitle = await Astro.slots.render('subtitle'),
  tagline,
  stats = [],

  id,
  isDark = false,
  classes = {},
  bg = await Astro.slots.render('bg'),
} = Astro.props
---

<WidgetWrapper {id} {isDark} containerClass={`max-w-6xl mx-auto ${classes?.container ?? ''}`} {bg}>
  <Headline {title} {subtitle} {tagline} />
  <div class="flex flex-wrap justify-center -m-4 text-center">
    {stats &&
      stats.map(({ amount, title, icon }) => (
        <div
          class="p-4 md:w-1/4 sm:w-1/2 w-full min-w-[220px] text-center md:border-r md:border-gray-200 md:last:border-none dark:md:border-slate-500 intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade intersect-quarter"
        >
          {icon && (
            <div class="flex items-center justify-center mx-auto mb-4 text-primary">
              <Icon name={icon} class="w-10 h-10" />
            </div>
          )}
          {amount && (
            <div class="font-heading text-primary text-[2.6rem] font-bold dark:text-white lg:text-5xl xl:text-6xl">
              {amount}
            </div>
          )}
          {title && (
            <div class="text-sm font-medium uppercase tracking-widest text-gray-800 dark:text-slate-400 lg:text-base">
              {title}
            </div>
          )}
        </div>
      ))}
  </div>
</WidgetWrapper>

`````

### Expected (prettier)

`````astro
---
import type { Stats as Props } from '~/types'
import WidgetWrapper from '~/components/ui/WidgetWrapper.astro'
import Headline from '~/components/ui/Headline.astro'
import { Icon } from 'astro-icon/components'

const {
  title = await Astro.slots.render('title'),
  subtitle = await Astro.slots.render('subtitle'),
  tagline,
  stats = [],

  id,
  isDark = false,
  classes = {},
  bg = await Astro.slots.render('bg'),
} = Astro.props
---

<WidgetWrapper {id} {isDark} containerClass={`max-w-6xl mx-auto ${classes?.container ?? ''}`} {bg}>
  <Headline {title} {subtitle} {tagline} />
  <div class="flex flex-wrap justify-center -m-4 text-center">
    {stats &&
      stats.map(({ amount, title, icon }) => <div
        class="p-4 md:w-1/4 sm:w-1/2 w-full min-w-[220px] text-center md:border-r md:border-gray-200 md:last:border-none dark:md:border-slate-500 intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade intersect-quarter"
      >
        {icon && <div class="flex items-center justify-center mx-auto mb-4 text-primary">
          <Icon name={icon} class="w-10 h-10" />
        </div>}
        {amount && <div
          class="font-heading text-primary text-[2.6rem] font-bold dark:text-white lg:text-5xl xl:text-6xl"
        >
          {amount}
        </div>}
        {title && <div
          class="text-sm font-medium uppercase tracking-widest text-gray-800 dark:text-slate-400 lg:text-base"
        >
          {title}
        </div>}
      </div>)}
  </div>
</WidgetWrapper>

`````
