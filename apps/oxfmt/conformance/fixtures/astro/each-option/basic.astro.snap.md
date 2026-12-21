# Input

`````astro
---
import b from "b"
import a from "a"
const   items=[1,2,3]
if (!items) return Astro.redirect('/404')
---
<div class="p-4 flex bg-red-500"><Foo   title={ "x" } />
{items.map((i)=><p>{i}</p>)}
</div>
<script>
const x   = 1
</script>
<style>
div{color:red}
</style>

`````

# Output

## `{"astro":{}}`

`````astro
---
import b from "b";
import a from "a";
const items = [1, 2, 3];
if (!items) return Astro.redirect("/404");
---

<div class="p-4 flex bg-red-500">
  <Foo title={"x"} />
  {items.map((i) => (
    <p>{i}</p>
  ))}
</div>
<script>
  const x = 1;
</script>
<style>
  div {
    color: red;
  }
</style>

`````

## `{"astro":{"skipFrontmatter":true}}`

`````astro
---
import b from "b"
import a from "a"
const   items=[1,2,3]
if (!items) return Astro.redirect('/404')
---

<div class="p-4 flex bg-red-500">
  <Foo title={"x"} />
  {items.map((i) => (
    <p>{i}</p>
  ))}
</div>
<script>
  const x = 1;
</script>
<style>
  div {
    color: red;
  }
</style>

`````

## `{"astro":{"allowShorthand":true,"skipFrontmatter":false,"compressHTML":"html"}}`

`````astro
---
import b from "b";
import a from "a";
const items = [1, 2, 3];
if (!items) return Astro.redirect("/404");
---

<div class="p-4 flex bg-red-500">
  <Foo title={"x"} />
  {items.map((i) => (
    <p>{i}</p>
  ))}
</div>
<script>
  const x = 1;
</script>
<style>
  div {
    color: red;
  }
</style>

`````

## `{}`

`````astro
---
import b from "b";
import a from "a";
const items = [1, 2, 3];
if (!items) return Astro.redirect("/404");
---

<div class="p-4 flex bg-red-500">
  <Foo title={"x"} />
  {items.map((i) => (
    <p>{i}</p>
  ))}
</div>
<script>
  const x = 1;
</script>
<style>
  div {
    color: red;
  }
</style>

`````

## `{"astro":false}`

`````astro
---
import b from "b";
import a from "a";
const items = [1, 2, 3];
if (!items) return Astro.redirect("/404");
---

<div class="p-4 flex bg-red-500">
  <Foo title={"x"} />
  {items.map((i) => (
    <p>{i}</p>
  ))}
</div>
<script>
  const x = 1;
</script>
<style>
  div {
    color: red;
  }
</style>

`````

## `{"astro":{},"sortImports":{}}`

`````astro
---
import a from "a";
import b from "b";
const items = [1, 2, 3];
if (!items) return Astro.redirect("/404");
---

<div class="p-4 flex bg-red-500">
  <Foo title={"x"} />
  {items.map((i) => (
    <p>{i}</p>
  ))}
</div>
<script>
  const x = 1;
</script>
<style>
  div {
    color: red;
  }
</style>

`````

## `{"astro":{},"sortTailwindcss":{}}`

`````astro
---
import b from "b";
import a from "a";
const items = [1, 2, 3];
if (!items) return Astro.redirect("/404");
---

<div class="flex bg-red-500 p-4">
  <Foo title={"x"} />
  {items.map((i) => (
    <p>{i}</p>
  ))}
</div>
<script>
  const x = 1;
</script>
<style>
  div {
    color: red;
  }
</style>

`````
