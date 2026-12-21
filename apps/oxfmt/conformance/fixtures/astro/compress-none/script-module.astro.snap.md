# Input

`````astro
---
const r = await
  fetch("/x")
let a = b <!--c
---

<p>{a <!--b}</p>
<script>
  let hoisted = await
    f()
</script>
<script type={module}>
  let dynamicType = await
    f()
</script>
<script type="module" is:inline>
  let inlineModule = await
    f()
</script>
<script is:inline>
  let classic = await
    f()
</script>
<svg><script>
  let inSvg = await
    f()
</script></svg>

`````

# Output

## `{"printWidth":80,"astro":{"compressHTML":"none"}}`

`````astro
---
const r = await fetch("/x");
let a = b < !--c;
---

<p>{a < !--b}</p>
<script>
  let hoisted = await f();
</script>
<script type={module}>
  let dynamicType = await;
  f();
</script>
<script type="module" is:inline>
  let inlineModule = await f();
</script>
<script is:inline>
  let classic = await;
  f();
</script>
<svg>
  <script>
    let inSvg = await;
    f();
  </script>
</svg>

`````
