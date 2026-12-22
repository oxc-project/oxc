# externals/astrowind/components/widgets/Contact.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -23,10 +23,12 @@
 
 <WidgetWrapper {id} {isDark} containerClass={`max-w-7xl mx-auto ${classes?.container ?? ''}`} {bg}>
   <Headline {title} {subtitle} {tagline} />
 
-  {inputs && <div
-    class="flex flex-col max-w-xl mx-auto rounded-lg backdrop-blur border border-gray-200 dark:border-gray-700 bg-white dark:bg-slate-900 shadow p-4 sm:p-6 lg:p-8 w-full"
-  >
-    <FormContainer {inputs} {textarea} {disclaimer} {button} {description} />
-  </div>}
+  {inputs && (
+    <div
+      class="flex flex-col max-w-xl mx-auto rounded-lg backdrop-blur border border-gray-200 dark:border-gray-700 bg-white dark:bg-slate-900 shadow p-4 sm:p-6 lg:p-8 w-full"
+    >
+      <FormContainer {inputs} {textarea} {disclaimer} {button} {description} />
+    </div>
+  )}
 </WidgetWrapper>

`````

### Actual (oxfmt)

`````astro
---
import FormContainer from '~/components/ui/Form.astro'
import Headline from '~/components/ui/Headline.astro'
import WidgetWrapper from '~/components/ui/WidgetWrapper.astro'
import type { Contact as Props } from '~/types'

const {
  title = await Astro.slots.render('title'),
  subtitle = await Astro.slots.render('subtitle'),
  tagline = await Astro.slots.render('tagline'),
  inputs,
  textarea,
  disclaimer,
  button,
  description,

  id,
  isDark = false,
  classes = {},
  bg = await Astro.slots.render('bg'),
} = Astro.props
---

<WidgetWrapper {id} {isDark} containerClass={`max-w-7xl mx-auto ${classes?.container ?? ''}`} {bg}>
  <Headline {title} {subtitle} {tagline} />

  {inputs && (
    <div
      class="flex flex-col max-w-xl mx-auto rounded-lg backdrop-blur border border-gray-200 dark:border-gray-700 bg-white dark:bg-slate-900 shadow p-4 sm:p-6 lg:p-8 w-full"
    >
      <FormContainer {inputs} {textarea} {disclaimer} {button} {description} />
    </div>
  )}
</WidgetWrapper>

`````

### Expected (prettier)

`````astro
---
import FormContainer from '~/components/ui/Form.astro'
import Headline from '~/components/ui/Headline.astro'
import WidgetWrapper from '~/components/ui/WidgetWrapper.astro'
import type { Contact as Props } from '~/types'

const {
  title = await Astro.slots.render('title'),
  subtitle = await Astro.slots.render('subtitle'),
  tagline = await Astro.slots.render('tagline'),
  inputs,
  textarea,
  disclaimer,
  button,
  description,

  id,
  isDark = false,
  classes = {},
  bg = await Astro.slots.render('bg'),
} = Astro.props
---

<WidgetWrapper {id} {isDark} containerClass={`max-w-7xl mx-auto ${classes?.container ?? ''}`} {bg}>
  <Headline {title} {subtitle} {tagline} />

  {inputs && <div
    class="flex flex-col max-w-xl mx-auto rounded-lg backdrop-blur border border-gray-200 dark:border-gray-700 bg-white dark:bg-slate-900 shadow p-4 sm:p-6 lg:p-8 w-full"
  >
    <FormContainer {inputs} {textarea} {disclaimer} {button} {description} />
  </div>}
</WidgetWrapper>

`````
