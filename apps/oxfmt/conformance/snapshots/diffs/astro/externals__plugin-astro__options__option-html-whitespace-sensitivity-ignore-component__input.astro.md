# externals/plugin-astro/options/option-html-whitespace-sensitivity-ignore-component/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -8,9 +8,8 @@
       Prettier Plugin for Astro (using HTML element)
     </a>
   </li>
   <li>
-    <Link href="https://github.com/withastro/prettier-plugin-astro">
-      Prettier Plugin for Astro (using component)
-    </Link>
+    <Link href="https://github.com/withastro/prettier-plugin-astro">Prettier
+      Plugin for Astro (using component)</Link>
   </li>
 </ul>

`````

### Actual (oxfmt)

`````astro
---
import Link from "@/components/link.astro";
---

<ul>
  <li>
    <a href="https://github.com/withastro/prettier-plugin-astro">
      Prettier Plugin for Astro (using HTML element)
    </a>
  </li>
  <li>
    <Link href="https://github.com/withastro/prettier-plugin-astro">Prettier
      Plugin for Astro (using component)</Link>
  </li>
</ul>

`````

### Expected (prettier)

`````astro
---
import Link from "@/components/link.astro";
---

<ul>
  <li>
    <a href="https://github.com/withastro/prettier-plugin-astro">
      Prettier Plugin for Astro (using HTML element)
    </a>
  </li>
  <li>
    <Link href="https://github.com/withastro/prettier-plugin-astro">
      Prettier Plugin for Astro (using component)
    </Link>
  </li>
</ul>

`````
