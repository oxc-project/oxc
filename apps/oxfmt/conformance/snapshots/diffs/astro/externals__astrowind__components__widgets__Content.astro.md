# externals/astrowind/components/widgets/Content.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -54,63 +54,73 @@
     <div class={`md:flex ${isReversed ? 'md:flex-row-reverse' : ''} md:gap-16`}>
       <div class="md:basis-1/2 self-center">
         {content && <div class="mb-12 text-lg dark:text-slate-400" set:html={content} />}
 
-        {callToAction && <div class="mt-[-40px] mb-8 text-primary">
-          <Button variant="link" {...callToAction} />
-        </div>}
+        {callToAction && (
+          <div class="mt-[-40px] mb-8 text-primary">
+            <Button variant="link" {...callToAction} />
+          </div>
+        )}
 
-        {items.length > 0 && <div class:list={['grid mx-auto gap-y-4 md:gap-y-8 gap-8', columnsClass]}>
-          {items.map(({ title: itemTitle, description, icon, callToAction }) => <div
-            class="intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade"
-          >
-            <div class="flex flex-row max-w-none">
-              <div class="flex justify-center">
-                <Icon
-                  name={icon || 'tabler:check'}
-                  class="flex h-7 w-7 items-center justify-center rounded-full bg-green-600 dark:bg-green-700 text-gray-50 p-1 mr-2 rtl:mr-0 rtl:ml-2"
-                />
+        {items.length > 0 && (
+          <div class:list={['grid mx-auto gap-y-4 md:gap-y-8 gap-8', columnsClass]}>
+            {items.map(({ title: itemTitle, description, icon, callToAction }) => (
+              <div class="intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade">
+                <div class="flex flex-row max-w-none">
+                  <div class="flex justify-center">
+                    <Icon
+                      name={icon || 'tabler:check'}
+                      class="flex h-7 w-7 items-center justify-center rounded-full bg-green-600 dark:bg-green-700 text-gray-50 p-1 mr-2 rtl:mr-0 rtl:ml-2"
+                    />
+                  </div>
+                  <div class="mt-0.5">
+                    {itemTitle && (
+                      <h3 class="text-lg font-medium leading-6 dark:text-white ml-2 rtl:ml-0 rtl:mr-2">
+                        {itemTitle}
+                      </h3>
+                    )}
+                    {description && (
+                      <p
+                        class:list={[{ 'mt-3': itemTitle }, 'text-muted dark:text-slate-400 ml-2 rtl:ml-0 rtl:mr-2']}
+                        set:html={description}
+                      />
+                    )}
+                    {callToAction && (
+                      <div
+                        class:list={[
+                          { 'mt-3': itemTitle || description },
+                          'text-lg font-medium leading-6 dark:text-white ml-2 rtl:ml-0 rtl:mr-2',
+                        ]}
+                      >
+                        <Button variant="link" {...callToAction} />
+                      </div>
+                    )}
+                  </div>
+                </div>
               </div>
-              <div class="mt-0.5">
-                {itemTitle && <h3 class="text-lg font-medium leading-6 dark:text-white ml-2 rtl:ml-0 rtl:mr-2">
-                  {itemTitle}
-                </h3>}
-                {description && (
-                  <p
-                    class:list={[{ 'mt-3': itemTitle }, 'text-muted dark:text-slate-400 ml-2 rtl:ml-0 rtl:mr-2']}
-                    set:html={description}
-                  />
-                )}
-                {callToAction && <div
-                  class:list={[
-                    { 'mt-3': itemTitle || description },
-                    'text-lg font-medium leading-6 dark:text-white ml-2 rtl:ml-0 rtl:mr-2',
-                  ]}
-                >
-                  <Button variant="link" {...callToAction} />
-                </div>}
-              </div>
-            </div>
-          </div>)}
-        </div>}
+            ))}
+          </div>
+        )}
       </div>
       <div aria-hidden="true" class="mt-10 md:mt-0 md:basis-1/2">
-        {image && <div class="relative m-auto max-w-4xl">
-          {typeof image === 'string' ? (
-            <Fragment set:html={image} />
-          ) : (
-            <Image
-              class="mx-auto w-full rounded-lg bg-gray-500 shadow-lg"
-              width={500}
-              height={500}
-              widths={[400, 768]}
-              sizes="(max-width: 768px) 100vw, 432px"
-              layout="constrained"
-              format="webp"
-              {...image}
-            />
-          )}
-        </div>}
+        {image && (
+          <div class="relative m-auto max-w-4xl">
+            {typeof image === 'string' ? (
+              <Fragment set:html={image} />
+            ) : (
+              <Image
+                class="mx-auto w-full rounded-lg bg-gray-500 shadow-lg"
+                width={500}
+                height={500}
+                widths={[400, 768]}
+                sizes="(max-width: 768px) 100vw, 432px"
+                layout="constrained"
+                format="webp"
+                {...image}
+              />
+            )}
+          </div>
+        )}
       </div>
     </div>
   </div>
 </WidgetWrapper>

`````

### Actual (oxfmt)

`````astro
---
import { Icon } from 'astro-icon/components'
import Button from '~/components/ui/Button.astro'
import Headline from '~/components/ui/Headline.astro'
import WidgetWrapper from '~/components/ui/WidgetWrapper.astro'
import Image from '~/components/common/Image.astro'
import type { Content as Props } from '~/types'

const {
  title = await Astro.slots.render('title'),
  subtitle = await Astro.slots.render('subtitle'),
  tagline,
  content = await Astro.slots.render('content'),
  callToAction,
  items = [],
  columns,
  image = await Astro.slots.render('image'),
  isReversed = false,
  isAfterContent = false,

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

<WidgetWrapper
  {id}
  {isDark}
  containerClass={`max-w-7xl mx-auto ${isAfterContent ? 'pt-0 md:pt-0 lg:pt-0' : ''} ${classes?.container ?? ''}`}
  {bg}
>
  <Headline
    {title}
    {subtitle}
    {tagline}
    classes={{
      container: 'max-w-xl sm:mx-auto lg:max-w-2xl',
      title: 'text-4xl md:text-5xl font-bold tracking-tighter mb-4 font-heading',
      subtitle: 'max-w-3xl mx-auto sm:text-center text-xl text-muted dark:text-slate-400',
    }}
  />
  <div class="mx-auto max-w-7xl p-4 md:px-8">
    <div class={`md:flex ${isReversed ? 'md:flex-row-reverse' : ''} md:gap-16`}>
      <div class="md:basis-1/2 self-center">
        {content && <div class="mb-12 text-lg dark:text-slate-400" set:html={content} />}

        {callToAction && (
          <div class="mt-[-40px] mb-8 text-primary">
            <Button variant="link" {...callToAction} />
          </div>
        )}

        {items.length > 0 && (
          <div class:list={['grid mx-auto gap-y-4 md:gap-y-8 gap-8', columnsClass]}>
            {items.map(({ title: itemTitle, description, icon, callToAction }) => (
              <div class="intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade">
                <div class="flex flex-row max-w-none">
                  <div class="flex justify-center">
                    <Icon
                      name={icon || 'tabler:check'}
                      class="flex h-7 w-7 items-center justify-center rounded-full bg-green-600 dark:bg-green-700 text-gray-50 p-1 mr-2 rtl:mr-0 rtl:ml-2"
                    />
                  </div>
                  <div class="mt-0.5">
                    {itemTitle && (
                      <h3 class="text-lg font-medium leading-6 dark:text-white ml-2 rtl:ml-0 rtl:mr-2">
                        {itemTitle}
                      </h3>
                    )}
                    {description && (
                      <p
                        class:list={[{ 'mt-3': itemTitle }, 'text-muted dark:text-slate-400 ml-2 rtl:ml-0 rtl:mr-2']}
                        set:html={description}
                      />
                    )}
                    {callToAction && (
                      <div
                        class:list={[
                          { 'mt-3': itemTitle || description },
                          'text-lg font-medium leading-6 dark:text-white ml-2 rtl:ml-0 rtl:mr-2',
                        ]}
                      >
                        <Button variant="link" {...callToAction} />
                      </div>
                    )}
                  </div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
      <div aria-hidden="true" class="mt-10 md:mt-0 md:basis-1/2">
        {image && (
          <div class="relative m-auto max-w-4xl">
            {typeof image === 'string' ? (
              <Fragment set:html={image} />
            ) : (
              <Image
                class="mx-auto w-full rounded-lg bg-gray-500 shadow-lg"
                width={500}
                height={500}
                widths={[400, 768]}
                sizes="(max-width: 768px) 100vw, 432px"
                layout="constrained"
                format="webp"
                {...image}
              />
            )}
          </div>
        )}
      </div>
    </div>
  </div>
</WidgetWrapper>

`````

### Expected (prettier)

`````astro
---
import { Icon } from 'astro-icon/components'
import Button from '~/components/ui/Button.astro'
import Headline from '~/components/ui/Headline.astro'
import WidgetWrapper from '~/components/ui/WidgetWrapper.astro'
import Image from '~/components/common/Image.astro'
import type { Content as Props } from '~/types'

const {
  title = await Astro.slots.render('title'),
  subtitle = await Astro.slots.render('subtitle'),
  tagline,
  content = await Astro.slots.render('content'),
  callToAction,
  items = [],
  columns,
  image = await Astro.slots.render('image'),
  isReversed = false,
  isAfterContent = false,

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

<WidgetWrapper
  {id}
  {isDark}
  containerClass={`max-w-7xl mx-auto ${isAfterContent ? 'pt-0 md:pt-0 lg:pt-0' : ''} ${classes?.container ?? ''}`}
  {bg}
>
  <Headline
    {title}
    {subtitle}
    {tagline}
    classes={{
      container: 'max-w-xl sm:mx-auto lg:max-w-2xl',
      title: 'text-4xl md:text-5xl font-bold tracking-tighter mb-4 font-heading',
      subtitle: 'max-w-3xl mx-auto sm:text-center text-xl text-muted dark:text-slate-400',
    }}
  />
  <div class="mx-auto max-w-7xl p-4 md:px-8">
    <div class={`md:flex ${isReversed ? 'md:flex-row-reverse' : ''} md:gap-16`}>
      <div class="md:basis-1/2 self-center">
        {content && <div class="mb-12 text-lg dark:text-slate-400" set:html={content} />}

        {callToAction && <div class="mt-[-40px] mb-8 text-primary">
          <Button variant="link" {...callToAction} />
        </div>}

        {items.length > 0 && <div class:list={['grid mx-auto gap-y-4 md:gap-y-8 gap-8', columnsClass]}>
          {items.map(({ title: itemTitle, description, icon, callToAction }) => <div
            class="intersect-once motion-safe:md:opacity-0 motion-safe:md:intersect:animate-fade"
          >
            <div class="flex flex-row max-w-none">
              <div class="flex justify-center">
                <Icon
                  name={icon || 'tabler:check'}
                  class="flex h-7 w-7 items-center justify-center rounded-full bg-green-600 dark:bg-green-700 text-gray-50 p-1 mr-2 rtl:mr-0 rtl:ml-2"
                />
              </div>
              <div class="mt-0.5">
                {itemTitle && <h3 class="text-lg font-medium leading-6 dark:text-white ml-2 rtl:ml-0 rtl:mr-2">
                  {itemTitle}
                </h3>}
                {description && (
                  <p
                    class:list={[{ 'mt-3': itemTitle }, 'text-muted dark:text-slate-400 ml-2 rtl:ml-0 rtl:mr-2']}
                    set:html={description}
                  />
                )}
                {callToAction && <div
                  class:list={[
                    { 'mt-3': itemTitle || description },
                    'text-lg font-medium leading-6 dark:text-white ml-2 rtl:ml-0 rtl:mr-2',
                  ]}
                >
                  <Button variant="link" {...callToAction} />
                </div>}
              </div>
            </div>
          </div>)}
        </div>}
      </div>
      <div aria-hidden="true" class="mt-10 md:mt-0 md:basis-1/2">
        {image && <div class="relative m-auto max-w-4xl">
          {typeof image === 'string' ? (
            <Fragment set:html={image} />
          ) : (
            <Image
              class="mx-auto w-full rounded-lg bg-gray-500 shadow-lg"
              width={500}
              height={500}
              widths={[400, 768]}
              sizes="(max-width: 768px) 100vw, 432px"
              layout="constrained"
              format="webp"
              {...image}
            />
          )}
        </div>}
      </div>
    </div>
  </div>
</WidgetWrapper>

`````
