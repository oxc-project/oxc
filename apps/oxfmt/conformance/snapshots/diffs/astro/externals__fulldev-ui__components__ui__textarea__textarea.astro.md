# externals/fulldev-ui/components/ui/textarea/textarea.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -18,6 +18,5 @@
     "cn-textarea placeholder:text-muted-foreground flex field-sizing-content min-h-16 w-full outline-none disabled:cursor-not-allowed disabled:opacity-50",
     className,
   )}
   {...props}
->
-</textarea>
+></textarea>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from "astro/types";

import { cn } from "@/lib/utils";

type Props = HTMLAttributes<"textarea">;

const {
  class: className,
  "data-slot": dataSlot = "textarea",
  ...props
} = Astro.props;
---

<textarea
  data-slot={dataSlot}
  class={cn(
    "cn-textarea placeholder:text-muted-foreground flex field-sizing-content min-h-16 w-full outline-none disabled:cursor-not-allowed disabled:opacity-50",
    className,
  )}
  {...props}
></textarea>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from "astro/types";

import { cn } from "@/lib/utils";

type Props = HTMLAttributes<"textarea">;

const {
  class: className,
  "data-slot": dataSlot = "textarea",
  ...props
} = Astro.props;
---

<textarea
  data-slot={dataSlot}
  class={cn(
    "cn-textarea placeholder:text-muted-foreground flex field-sizing-content min-h-16 w-full outline-none disabled:cursor-not-allowed disabled:opacity-50",
    className,
  )}
  {...props}
>
</textarea>

`````

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -14,6 +14,5 @@
     'cn-textarea placeholder:text-muted-foreground flex field-sizing-content min-h-16 w-full outline-none disabled:cursor-not-allowed disabled:opacity-50',
     className,
   )}
   {...props}
->
-</textarea>
+></textarea>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'

type Props = HTMLAttributes<'textarea'>

const { class: className, 'data-slot': dataSlot = 'textarea', ...props } = Astro.props
---

<textarea
  data-slot={dataSlot}
  class={cn(
    'cn-textarea placeholder:text-muted-foreground flex field-sizing-content min-h-16 w-full outline-none disabled:cursor-not-allowed disabled:opacity-50',
    className,
  )}
  {...props}
></textarea>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'

import { cn } from '@/lib/utils'

type Props = HTMLAttributes<'textarea'>

const { class: className, 'data-slot': dataSlot = 'textarea', ...props } = Astro.props
---

<textarea
  data-slot={dataSlot}
  class={cn(
    'cn-textarea placeholder:text-muted-foreground flex field-sizing-content min-h-16 w-full outline-none disabled:cursor-not-allowed disabled:opacity-50',
    className,
  )}
  {...props}
>
</textarea>

`````
