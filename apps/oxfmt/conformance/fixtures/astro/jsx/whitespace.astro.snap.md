# Input

`````astro
<a href="/">
  acme
</a>
<a href="/"> acme </a>
<p>feature middleware from <code>astro/hono</code> and <code>astro/fetch</code> are composed together, with your own middleware</p>
<p><b>x</b>
<i>y</i> <i>z</i></p>
<div>
</div>
<div> </div>
<Button>
  Code
</Button>
<Comp>
  <b>x</b>
  <i>y</i>
</Comp>
<Comp>a
  <b>x</b>
  b</Comp>
<div class="mx-auto flex w-full max-w-[84rem] flex-col gap-10 sm:flex-row sm:items-start sm:justify-between">x</div>
<div class="mx-auto flex w-full max-w-[84rem] flex-col gap-10 sm:flex-row" id="two-attributes-still-break">x</div>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<a href="/">acme</a>
<a href="/"> acme </a>
<p>
  feature middleware from <code>astro/hono</code> and <code>astro/fetch</code>{" "}
  are composed together, with your own middleware
</p>
<p>
  <b>x</b>
  <i>y</i> <i>z</i>
</p>
<div></div>
<div></div>
<Button>
  Code
</Button>
<Comp>
  <b>x</b>
  <i>y</i>
</Comp>
<Comp>a
  <b>x</b>
  b</Comp>
<div class="mx-auto flex w-full max-w-[84rem] flex-col gap-10 sm:flex-row sm:items-start sm:justify-between">
  x
</div>
<div
  class="mx-auto flex w-full max-w-[84rem] flex-col gap-10 sm:flex-row"
  id="two-attributes-still-break"
>
  x
</div>

`````
