# externals/fulldev-ui/components/blocks/faqs-1.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -29,26 +29,27 @@
     <div class="flex max-w-2xl flex-col items-center gap-5">
       <SectionTitle>{title}</SectionTitle>
       <SectionDescription>{description}</SectionDescription>
     </div>
-    {buttons && buttons.length > 0 && <div class="flex flex-wrap justify-center gap-3">
-      {buttons.map(({ href, label }, index) => <Button
-        as="a"
-        {href}
-        size="lg"
-        variant={index === 0 ? 'default' : 'secondary'}
-      >
-        {label}
-      </Button>)}
-    </div>}
+    {buttons && buttons.length > 0 && (
+      <div class="flex flex-wrap justify-center gap-3">
+        {buttons.map(({ href, label }, index) => (
+          <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'secondary'}>
+            {label}
+          </Button>
+        ))}
+      </div>
+    )}
   </SectionContainer>
   <SectionContainer>
     <div class="mx-auto w-full max-w-3xl">
       <Accordion collapsible defaultValue={defaultItem}>
-        {faqs.map((item) => <AccordionItem value={item.id}>
-          <AccordionTrigger>{item.question}</AccordionTrigger>
-          <AccordionContent>{item.answer}</AccordionContent>
-        </AccordionItem>)}
+        {faqs.map((item) => (
+          <AccordionItem value={item.id}>
+            <AccordionTrigger>{item.question}</AccordionTrigger>
+            <AccordionContent>{item.answer}</AccordionContent>
+          </AccordionItem>
+        ))}
       </Accordion>
     </div>
   </SectionContainer>
 </Section>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from '@/components/ui/accordion'
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  faqs: {
    id: string
    question: string
    answer: string
  }[]
  defaultItem?: string
  buttons?: {
    label: string
    href: string
  }[]
}

const { class: className, title, description, faqs, defaultItem, buttons, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8 items-center text-center">
    <div class="flex max-w-2xl flex-col items-center gap-5">
      <SectionTitle>{title}</SectionTitle>
      <SectionDescription>{description}</SectionDescription>
    </div>
    {buttons && buttons.length > 0 && (
      <div class="flex flex-wrap justify-center gap-3">
        {buttons.map(({ href, label }, index) => (
          <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'secondary'}>
            {label}
          </Button>
        ))}
      </div>
    )}
  </SectionContainer>
  <SectionContainer>
    <div class="mx-auto w-full max-w-3xl">
      <Accordion collapsible defaultValue={defaultItem}>
        {faqs.map((item) => (
          <AccordionItem value={item.id}>
            <AccordionTrigger>{item.question}</AccordionTrigger>
            <AccordionContent>{item.answer}</AccordionContent>
          </AccordionItem>
        ))}
      </Accordion>
    </div>
  </SectionContainer>
</Section>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from '@/components/ui/accordion'
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionDescription, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  faqs: {
    id: string
    question: string
    answer: string
  }[]
  defaultItem?: string
  buttons?: {
    label: string
    href: string
  }[]
}

const { class: className, title, description, faqs, defaultItem, buttons, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8 items-center text-center">
    <div class="flex max-w-2xl flex-col items-center gap-5">
      <SectionTitle>{title}</SectionTitle>
      <SectionDescription>{description}</SectionDescription>
    </div>
    {buttons && buttons.length > 0 && <div class="flex flex-wrap justify-center gap-3">
      {buttons.map(({ href, label }, index) => <Button
        as="a"
        {href}
        size="lg"
        variant={index === 0 ? 'default' : 'secondary'}
      >
        {label}
      </Button>)}
    </div>}
  </SectionContainer>
  <SectionContainer>
    <div class="mx-auto w-full max-w-3xl">
      <Accordion collapsible defaultValue={defaultItem}>
        {faqs.map((item) => <AccordionItem value={item.id}>
          <AccordionTrigger>{item.question}</AccordionTrigger>
          <AccordionContent>{item.answer}</AccordionContent>
        </AccordionItem>)}
      </Accordion>
    </div>
  </SectionContainer>
</Section>

`````
