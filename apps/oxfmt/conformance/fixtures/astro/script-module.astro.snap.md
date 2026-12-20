# Input

`````astro
---
const r = await
  fetch("/x");
let a = b <!--c;
let n = a as number;
---

<p>{r}</p>
<script>
  const s = await
    fetch("/y");
  let d = e <!--f;
</script>
<script type="module">
  let j = k <!--l;
</script>
<script is:inline>
  let m = o <!--p;
</script>
<script data-x>
  let q = s <!--t;
</script>
<svg><script>let u = v <!--w;</script></svg>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
---
const r = await fetch("/x");
let a = b < !--c;
let n = a as number;
---

<p>{r}</p>
<script>
  const s = await fetch("/y");
  let d = e < !--f;
</script>
<script type="module">
  let j = k < !--l;
</script>
<script is:inline>
  let m = o; <!--p;
</script>
<script data-x>
  let q = s; <!--t;
</script>
<svg>
  <script>
    let u = v; <!--w;
  </script>
</svg>

`````
