# externals/fulldev-ui/components/blocks/faqs-3.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -32,12 +32,14 @@
   </SectionContainer>
   <SectionContainer>
     <div class="mx-auto w-full max-w-3xl rounded-xl border px-6 py-2">
       <Accordion collapsible>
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
import { Badge } from '@/components/ui/badge'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  description: string
  faqs: {
    id: string
    question: string
    answer: string
  }[]
}

const { class: className, badge, title, description, faqs, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8 items-center text-center">
    <div class="flex max-w-2xl flex-col items-center gap-5">
      <Badge variant="secondary">{badge}</Badge>
      <SectionTitle>{title}</SectionTitle>
      <p class="text-muted-foreground text-base leading-relaxed text-balance">
        {description}
      </p>
    </div>
  </SectionContainer>
  <SectionContainer>
    <div class="mx-auto w-full max-w-3xl rounded-xl border px-6 py-2">
      <Accordion collapsible>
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
import { Badge } from '@/components/ui/badge'
import { Section, SectionContainer, SectionTitle } from '@/components/ui/section'

type Props = HTMLAttributes<'section'> & {
  badge: string
  title: string
  description: string
  faqs: {
    id: string
    question: string
    answer: string
  }[]
}

const { class: className, badge, title, description, faqs, ...props } = Astro.props
---

<Section class={cn('', className)} {...props}>
  <SectionContainer class="flex flex-col gap-8 items-center text-center">
    <div class="flex max-w-2xl flex-col items-center gap-5">
      <Badge variant="secondary">{badge}</Badge>
      <SectionTitle>{title}</SectionTitle>
      <p class="text-muted-foreground text-base leading-relaxed text-balance">
        {description}
      </p>
    </div>
  </SectionContainer>
  <SectionContainer>
    <div class="mx-auto w-full max-w-3xl rounded-xl border px-6 py-2">
      <Accordion collapsible>
        {faqs.map((item) => <AccordionItem value={item.id}>
          <AccordionTrigger>{item.question}</AccordionTrigger>
          <AccordionContent>{item.answer}</AccordionContent>
        </AccordionItem>)}
      </Accordion>
    </div>
  </SectionContainer>
</Section>

`````
