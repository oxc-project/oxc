# Input

`````astro
{c && (
  // just a note
  <div   a="1">y</div>
)}
{c && (
  // prettier-ignore
  <div   a="1"><pre>x</pre></div>
)}
{list.map((x) => /* prettier-ignore */ <li   a="1">{x}</li>)}
<p a={x // note
}>t</p>
{a // trailing
}
<div>{
  // note
  <p/>}</div>

`````

# Output

## `{"printWidth":80,"astro":{"compressHTML":"html"}}`

`````astro
{c && (
  // just a note
  <div a="1">y</div>
)}
{c && (
  // prettier-ignore
  <div   a="1"><pre>x</pre></div>
)}
{list.map((x) => (
  /* prettier-ignore */ <li   a="1">{x}</li>
))}
<p
  a={
    x // note
  }
>
  t
</p>
{
  a // trailing
}
<div>
  {
    // note
    <p />
  }
</div>

`````
