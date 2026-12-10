# Input

`````astro
---
const x = "a";
---

<div class="p-4 flex">static</div>
<div className="p-4 flex">static className</div>
<div class:list="p-4 flex">static class:list, not sorted</div>
<div title="p-4 flex">other</div>
<div class={`p-4 flex ${x}`}>expression</div>
<div class:list={["p-4 flex", { "m-2 block": x }]}>class:list</div>
<div title={"p-4 flex"}>other expression</div>
<Card class="p-4 flex" />
<Card class='p-4 flex' />
<Card myClassProp="p-4 flex" />
<Card title="p-4 flex" />
<Card class={`p-4 flex ${x}`} />
<Card class:list={["p-4 flex"]} />
<Card myClassProp={"p-4 flex"} />
<Card class="z-1 p-\
4 flex" />

`````

# Output

## `{"sortTailwindcss":{"attributes":["myClassProp"]},"astro":{}}`

`````astro
---
const x = "a";
---

<div class="flex p-4">static</div>
<div className="flex p-4">static className</div>
<div class:list="p-4 flex">static class:list, not sorted</div>
<div title="p-4 flex">other</div>
<div class={`flex p-4 ${x}`}>expression</div>
<div class:list={["flex p-4", { "m-2 block": x }]}>class:list</div>
<div title={"p-4 flex"}>other expression</div>
<Card class="flex p-4" />
<Card class="flex p-4" />
<Card myClassProp="flex p-4" />
<Card title="p-4 flex" />
<Card class={`flex p-4 ${x}`} />
<Card class:list={["flex p-4"]} />
<Card myClassProp={"flex p-4"} />
<Card
  class="z-1 p-\
4 flex"
/>

`````

## `{"sortTailwindcss":{"attributes":["myClassProp"]},"astro":{"compressHTML":"html"}}`

`````astro
---
const x = "a";
---

<div class="flex p-4">static</div>
<div className="flex p-4">static className</div>
<div class:list="p-4 flex">static class:list, not sorted</div>
<div title="p-4 flex">other</div>
<div class={`flex p-4 ${x}`}>expression</div>
<div class:list={["flex p-4", { "m-2 block": x }]}>class:list</div>
<div title={"p-4 flex"}>other expression</div>
<Card class="flex p-4" />
<Card class="flex p-4" />
<Card myClassProp="flex p-4" />
<Card title="p-4 flex" />
<Card class={`flex p-4 ${x}`} />
<Card class:list={["flex p-4"]} />
<Card myClassProp={"flex p-4"} />
<Card
  class="z-1 p-\
4 flex"
/>

`````
