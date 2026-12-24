# externals/fulldev-ui/components/blocks/faqs-4.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -22,12 +22,14 @@
     <div class="mx-auto w-full max-w-3xl">
       <SectionTitle>{title}</SectionTitle>
       <div class="mt-10">
         <Accordion collapsible>
-          {faqs.map((item) => <AccordionItem value={item.id}>
-            <AccordionTrigger>{item.question}</AccordionTrigger>
-            <AccordionContent>{item.answer}</AccordionContent>
-          </AccordionItem>)}
+          {faqs.map((item) => (
+            <AccordionItem value={item.id}>
+              <AccordionTrigger>{item.question}</AccordionTrigger>
+              <AccordionContent>{item.answer}</AccordionContent>
+            </AccordionItem>
+          ))}
         </Accordion>
       </div>
     </div>
   </SectionContainer>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from '@/components/ui/accordion'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  faqs: {
    id: string
    question: string
    answer: string
  }[]
}

const { class: className, title, faqs, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8 items-center">
    <div class="mx-auto w-full max-w-3xl">
      <SectionTitle>{title}</SectionTitle>
      <div class="mt-10">
        <Accordion collapsible>
          {faqs.map((item) => (
            <AccordionItem value={item.id}>
              <AccordionTrigger>{item.question}</AccordionTrigger>
              <AccordionContent>{item.answer}</AccordionContent>
            </AccordionItem>
          ))}
        </Accordion>
      </div>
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
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  faqs: {
    id: string
    question: string
    answer: string
  }[]
}

const { class: className, title, faqs, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8 items-center">
    <div class="mx-auto w-full max-w-3xl">
      <SectionTitle>{title}</SectionTitle>
      <div class="mt-10">
        <Accordion collapsible>
          {faqs.map((item) => <AccordionItem value={item.id}>
            <AccordionTrigger>{item.question}</AccordionTrigger>
            <AccordionContent>{item.answer}</AccordionContent>
          </AccordionItem>)}
        </Accordion>
      </div>
    </div>
  </SectionContainer>
</Section>

`````
