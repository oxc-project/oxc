# externals/fulldev-ui/components/ui/sheet/sheet-content.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -24,9 +24,9 @@
   <div
     data-slot="dialog-overlay"
     hidden
     class="cn-sheet-overlay fixed inset-0 z-50 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0"
-    style="z-index: calc(var(--dialog-overlay-stack-index, 0) * 2 + 100);"
+    style="z-index: calc(var(--dialog-overlay-stack-index, 0) * 2 + 100)"
   ></div>
   <div
     data-slot="dialog-content"
     data-side={side}

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from "astro/types";
import XIcon from "@lucide/astro/icons/x";

import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { DialogPortal } from "@/components/ui/dialog";

type Props = HTMLAttributes<"div"> & {
  side?: "top" | "right" | "bottom" | "left";
  showCloseButton?: boolean;
};

const {
  class: className,
  side = "right",
  showCloseButton = true,
  style,
  ...props
} = Astro.props;
---

<DialogPortal>
  <div
    data-slot="dialog-overlay"
    hidden
    class="cn-sheet-overlay fixed inset-0 z-50 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0"
    style="z-index: calc(var(--dialog-overlay-stack-index, 0) * 2 + 100)"
  ></div>
  <div
    data-slot="dialog-content"
    data-side={side}
    hidden
    class={cn(
      "cn-sheet-content outline-none data-ending-style:opacity-0 data-starting-style:opacity-0 data-[side=bottom]:data-ending-style:translate-y-[2.5rem] data-[side=bottom]:data-starting-style:translate-y-[2.5rem] data-[side=left]:data-ending-style:translate-x-[-2.5rem] data-[side=left]:data-starting-style:translate-x-[-2.5rem] data-[side=right]:data-ending-style:translate-x-[2.5rem] data-[side=right]:data-starting-style:translate-x-[2.5rem] data-[side=top]:data-ending-style:translate-y-[-2.5rem] data-[side=top]:data-starting-style:translate-y-[-2.5rem]",
      className,
    )}
    style={`z-index: calc(var(--dialog-content-stack-index, 0) * 2 + 101);${style ? ` ${style}` : ""}`}
    {...props}
  >
    <slot />
    {showCloseButton && (
      <Button
        type="button"
        data-slot="dialog-close"
        variant="ghost"
        size="icon-sm"
        class="cn-sheet-close"
      >
        <XIcon />
        <span class="sr-only">Close</span>
      </Button>
    )}
  </div>
</DialogPortal>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from "astro/types";
import XIcon from "@lucide/astro/icons/x";

import { cn } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { DialogPortal } from "@/components/ui/dialog";

type Props = HTMLAttributes<"div"> & {
  side?: "top" | "right" | "bottom" | "left";
  showCloseButton?: boolean;
};

const {
  class: className,
  side = "right",
  showCloseButton = true,
  style,
  ...props
} = Astro.props;
---

<DialogPortal>
  <div
    data-slot="dialog-overlay"
    hidden
    class="cn-sheet-overlay fixed inset-0 z-50 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0"
    style="z-index: calc(var(--dialog-overlay-stack-index, 0) * 2 + 100);"
  ></div>
  <div
    data-slot="dialog-content"
    data-side={side}
    hidden
    class={cn(
      "cn-sheet-content outline-none data-ending-style:opacity-0 data-starting-style:opacity-0 data-[side=bottom]:data-ending-style:translate-y-[2.5rem] data-[side=bottom]:data-starting-style:translate-y-[2.5rem] data-[side=left]:data-ending-style:translate-x-[-2.5rem] data-[side=left]:data-starting-style:translate-x-[-2.5rem] data-[side=right]:data-ending-style:translate-x-[2.5rem] data-[side=right]:data-starting-style:translate-x-[2.5rem] data-[side=top]:data-ending-style:translate-y-[-2.5rem] data-[side=top]:data-starting-style:translate-y-[-2.5rem]",
      className,
    )}
    style={`z-index: calc(var(--dialog-content-stack-index, 0) * 2 + 101);${style ? ` ${style}` : ""}`}
    {...props}
  >
    <slot />
    {showCloseButton && (
      <Button
        type="button"
        data-slot="dialog-close"
        variant="ghost"
        size="icon-sm"
        class="cn-sheet-close"
      >
        <XIcon />
        <span class="sr-only">Close</span>
      </Button>
    )}
  </div>
</DialogPortal>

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
@@ -32,16 +32,12 @@
     style={`z-index: calc(var(--dialog-content-stack-index, 0) * 2 + 101);${style ? ` ${style}` : ''}`}
     {...props}
   >
     <slot />
-    {showCloseButton && <Button
-      type="button"
-      data-slot="dialog-close"
-      variant="ghost"
-      size="icon-sm"
-      class="cn-sheet-close"
-    >
-      <XIcon />
-      <span class="sr-only">Close</span>
-    </Button>}
+    {showCloseButton && (
+      <Button type="button" data-slot="dialog-close" variant="ghost" size="icon-sm" class="cn-sheet-close">
+        <XIcon />
+        <span class="sr-only">Close</span>
+      </Button>
+    )}
   </div>
 </DialogPortal>

`````

### Actual (oxfmt)

`````astro
---
import type { HTMLAttributes } from 'astro/types'
import XIcon from '@lucide/astro/icons/x'

import { cn } from '@/lib/utils'
import { Button } from '@/components/ui/button'
import { DialogPortal } from '@/components/ui/dialog'

type Props = HTMLAttributes<'div'> & {
  side?: 'top' | 'right' | 'bottom' | 'left'
  showCloseButton?: boolean
}

const { class: className, side = 'right', showCloseButton = true, style, ...props } = Astro.props
---

<DialogPortal>
  <div
    data-slot="dialog-overlay"
    hidden
    class="cn-sheet-overlay fixed inset-0 z-50 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0"
    style="z-index: calc(var(--dialog-overlay-stack-index, 0) * 2 + 100)"
  ></div>
  <div
    data-slot="dialog-content"
    data-side={side}
    hidden
    class={cn(
      'cn-sheet-content outline-none data-ending-style:opacity-0 data-starting-style:opacity-0 data-[side=bottom]:data-ending-style:translate-y-[2.5rem] data-[side=bottom]:data-starting-style:translate-y-[2.5rem] data-[side=left]:data-ending-style:translate-x-[-2.5rem] data-[side=left]:data-starting-style:translate-x-[-2.5rem] data-[side=right]:data-ending-style:translate-x-[2.5rem] data-[side=right]:data-starting-style:translate-x-[2.5rem] data-[side=top]:data-ending-style:translate-y-[-2.5rem] data-[side=top]:data-starting-style:translate-y-[-2.5rem]',
      className,
    )}
    style={`z-index: calc(var(--dialog-content-stack-index, 0) * 2 + 101);${style ? ` ${style}` : ''}`}
    {...props}
  >
    <slot />
    {showCloseButton && (
      <Button type="button" data-slot="dialog-close" variant="ghost" size="icon-sm" class="cn-sheet-close">
        <XIcon />
        <span class="sr-only">Close</span>
      </Button>
    )}
  </div>
</DialogPortal>

`````

### Expected (prettier)

`````astro
---
import type { HTMLAttributes } from 'astro/types'
import XIcon from '@lucide/astro/icons/x'

import { cn } from '@/lib/utils'
import { Button } from '@/components/ui/button'
import { DialogPortal } from '@/components/ui/dialog'

type Props = HTMLAttributes<'div'> & {
  side?: 'top' | 'right' | 'bottom' | 'left'
  showCloseButton?: boolean
}

const { class: className, side = 'right', showCloseButton = true, style, ...props } = Astro.props
---

<DialogPortal>
  <div
    data-slot="dialog-overlay"
    hidden
    class="cn-sheet-overlay fixed inset-0 z-50 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0"
    style="z-index: calc(var(--dialog-overlay-stack-index, 0) * 2 + 100)"
  ></div>
  <div
    data-slot="dialog-content"
    data-side={side}
    hidden
    class={cn(
      'cn-sheet-content outline-none data-ending-style:opacity-0 data-starting-style:opacity-0 data-[side=bottom]:data-ending-style:translate-y-[2.5rem] data-[side=bottom]:data-starting-style:translate-y-[2.5rem] data-[side=left]:data-ending-style:translate-x-[-2.5rem] data-[side=left]:data-starting-style:translate-x-[-2.5rem] data-[side=right]:data-ending-style:translate-x-[2.5rem] data-[side=right]:data-starting-style:translate-x-[2.5rem] data-[side=top]:data-ending-style:translate-y-[-2.5rem] data-[side=top]:data-starting-style:translate-y-[-2.5rem]',
      className,
    )}
    style={`z-index: calc(var(--dialog-content-stack-index, 0) * 2 + 101);${style ? ` ${style}` : ''}`}
    {...props}
  >
    <slot />
    {showCloseButton && <Button
      type="button"
      data-slot="dialog-close"
      variant="ghost"
      size="icon-sm"
      class="cn-sheet-close"
    >
      <XIcon />
      <span class="sr-only">Close</span>
    </Button>}
  </div>
</DialogPortal>

`````
