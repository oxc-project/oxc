# externals/astrowind/components/widgets/Steps.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -34,23 +34,25 @@
         }}
       />
       <Timeline {items} classes={classes?.items as Record<string, never>} />
     </div>
-    {image && <div class="relative md:basis-1/2">
-      {typeof image === 'string' ? (
-        <Fragment set:html={image} />
-      ) : (
-        <Image
-          class="inset-0 object-cover object-top w-full rounded-md shadow-lg md:absolute md:h-full bg-gray-400 dark:bg-slate-700"
-          widths={[400, 768]}
-          sizes="(max-width: 768px) 100vw, 432px"
-          width={432}
-          height={768}
-          layout="cover"
-          format="webp"
-          src={image?.src}
-          alt={image?.alt || ''}
-        />
-      )}
-    </div>}
+    {image && (
+      <div class="relative md:basis-1/2">
+        {typeof image === 'string' ? (
+          <Fragment set:html={image} />
+        ) : (
+          <Image
+            class="inset-0 object-cover object-top w-full rounded-md shadow-lg md:absolute md:h-full bg-gray-400 dark:bg-slate-700"
+            widths={[400, 768]}
+            sizes="(max-width: 768px) 100vw, 432px"
+            width={432}
+            height={768}
+            layout="cover"
+            format="webp"
+            src={image?.src}
+            alt={image?.alt || ''}
+          />
+        )}
+      </div>
+    )}
   </div>
 </WidgetWrapper>

`````

### Actual (oxfmt)

`````astro
---
import WidgetWrapper from '~/components/ui/WidgetWrapper.astro'
import Timeline from '~/components/ui/Timeline.astro'
import Headline from '~/components/ui/Headline.astro'
import Image from '~/components/common/Image.astro'
import type { Steps as Props } from '~/types'

const {
  title = await Astro.slots.render('title'),
  subtitle = await Astro.slots.render('subtitle'),
  tagline = await Astro.slots.render('tagline'),
  items = [],
  image = await Astro.slots.render('image'),
  isReversed = false,

  id,
  isDark = false,
  classes = {},
  bg = await Astro.slots.render('bg'),
} = Astro.props
---

<WidgetWrapper {id} {isDark} containerClass={`max-w-5xl ${classes?.container ?? ''}`} {bg}>
  <div class:list={['flex flex-col gap-8 md:gap-12', { 'md:flex-row-reverse': isReversed }, { 'md:flex-row': image }]}>
    <div class:list={['md:py-4 md:self-center', { 'md:basis-1/2': image }, { 'w-full': !image }]}>
      <Headline
        {title}
        {subtitle}
        {tagline}
        classes={{
          container: 'text-left rtl:text-right',
          title: 'text-3xl lg:text-4xl',
          ...((classes?.headline as object) ?? {}),
        }}
      />
      <Timeline {items} classes={classes?.items as Record<string, never>} />
    </div>
    {image && (
      <div class="relative md:basis-1/2">
        {typeof image === 'string' ? (
          <Fragment set:html={image} />
        ) : (
          <Image
            class="inset-0 object-cover object-top w-full rounded-md shadow-lg md:absolute md:h-full bg-gray-400 dark:bg-slate-700"
            widths={[400, 768]}
            sizes="(max-width: 768px) 100vw, 432px"
            width={432}
            height={768}
            layout="cover"
            format="webp"
            src={image?.src}
            alt={image?.alt || ''}
          />
        )}
      </div>
    )}
  </div>
</WidgetWrapper>

`````

### Expected (prettier)

`````astro
---
import WidgetWrapper from '~/components/ui/WidgetWrapper.astro'
import Timeline from '~/components/ui/Timeline.astro'
import Headline from '~/components/ui/Headline.astro'
import Image from '~/components/common/Image.astro'
import type { Steps as Props } from '~/types'

const {
  title = await Astro.slots.render('title'),
  subtitle = await Astro.slots.render('subtitle'),
  tagline = await Astro.slots.render('tagline'),
  items = [],
  image = await Astro.slots.render('image'),
  isReversed = false,

  id,
  isDark = false,
  classes = {},
  bg = await Astro.slots.render('bg'),
} = Astro.props
---

<WidgetWrapper {id} {isDark} containerClass={`max-w-5xl ${classes?.container ?? ''}`} {bg}>
  <div class:list={['flex flex-col gap-8 md:gap-12', { 'md:flex-row-reverse': isReversed }, { 'md:flex-row': image }]}>
    <div class:list={['md:py-4 md:self-center', { 'md:basis-1/2': image }, { 'w-full': !image }]}>
      <Headline
        {title}
        {subtitle}
        {tagline}
        classes={{
          container: 'text-left rtl:text-right',
          title: 'text-3xl lg:text-4xl',
          ...((classes?.headline as object) ?? {}),
        }}
      />
      <Timeline {items} classes={classes?.items as Record<string, never>} />
    </div>
    {image && <div class="relative md:basis-1/2">
      {typeof image === 'string' ? (
        <Fragment set:html={image} />
      ) : (
        <Image
          class="inset-0 object-cover object-top w-full rounded-md shadow-lg md:absolute md:h-full bg-gray-400 dark:bg-slate-700"
          widths={[400, 768]}
          sizes="(max-width: 768px) 100vw, 432px"
          width={432}
          height={768}
          layout="cover"
          format="webp"
          src={image?.src}
          alt={image?.alt || ''}
        />
      )}
    </div>}
  </div>
</WidgetWrapper>

`````
