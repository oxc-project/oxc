# Input

`````astro
---
---
<p a // c
 /* d > e */ b>x</p>
<div class="a" // trailing
  id="b">x</div>
<p a /* c */ b>x</p>
<Comp a // c
  b />

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
---
---

<p
  a // c
  /* d > e */ b
>
  x
</p>
<div
  class="a" // trailing
  id="b"
>
  x
</div>
<p a /* c */ b>
  x
</p>
<Comp
  a // c
  b
/>

`````
