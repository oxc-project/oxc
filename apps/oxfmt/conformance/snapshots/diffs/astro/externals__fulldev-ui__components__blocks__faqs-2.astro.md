# externals/fulldev-ui/components/blocks/faqs-2.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -31,25 +31,24 @@
         <p class="text-muted-foreground mt-4 text-base leading-relaxed text-balance">
           {description}
         </p>
         <div class="mt-8 flex flex-wrap gap-3">
-          {buttons.map(({ href, label }, index) => <Button
-            as="a"
-            {href}
-            size="lg"
-            variant={index === 0 ? 'default' : 'secondary'}
-          >
-            {label}
-          </Button>)}
+          {buttons.map(({ href, label }, index) => (
+            <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'secondary'}>
+              {label}
+            </Button>
+          ))}
         </div>
       </div>
 
       <div>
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
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  faqs: {
    id: string
    question: string
    answer: string
  }[]
  buttons: {
    label: string
    href: string
  }[]
}

const { class: className, title, description, faqs, buttons, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer>
    <div class="grid gap-12 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.5fr)] lg:gap-16">
      <div class="lg:sticky lg:top-24 lg:self-start">
        <SectionTitle>{title}</SectionTitle>
        <p class="text-muted-foreground mt-4 text-base leading-relaxed text-balance">
          {description}
        </p>
        <div class="mt-8 flex flex-wrap gap-3">
          {buttons.map(({ href, label }, index) => (
            <Button as="a" {href} size="lg" variant={index === 0 ? 'default' : 'secondary'}>
              {label}
            </Button>
          ))}
        </div>
      </div>

      <div>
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
import { Button } from '@/components/ui/button'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  title: string
  description: string
  faqs: {
    id: string
    question: string
    answer: string
  }[]
  buttons: {
    label: string
    href: string
  }[]
}

const { class: className, title, description, faqs, buttons, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer>
    <div class="grid gap-12 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.5fr)] lg:gap-16">
      <div class="lg:sticky lg:top-24 lg:self-start">
        <SectionTitle>{title}</SectionTitle>
        <p class="text-muted-foreground mt-4 text-base leading-relaxed text-balance">
          {description}
        </p>
        <div class="mt-8 flex flex-wrap gap-3">
          {buttons.map(({ href, label }, index) => <Button
            as="a"
            {href}
            size="lg"
            variant={index === 0 ? 'default' : 'secondary'}
          >
            {label}
          </Button>)}
        </div>
      </div>

      <div>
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
