# externals/plugin-astro/options/option-astro-allow-shorthand-false/input.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,5 +1,6 @@
 ---
 import Comp from './comp.astro'
 ---
 
-<Comp {options} /> <Comp {options} />
+<Comp {options} />
+<Comp {options} />

`````

### Actual (oxfmt)

`````astro
---
import Comp from './comp.astro'
---

<Comp {options} />
<Comp {options} />

`````

### Expected (prettier)

`````astro
---
import Comp from './comp.astro'
---

<Comp {options} /> <Comp {options} />

`````
