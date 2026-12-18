# Input

`````astro
{/* prettier-ignore */}<pre>x</pre>
<p>{/* prettier-ignore */}<textarea>a</textarea></p>
{/* prettier-ignore */}
<div   a="1"  @click="f( )">x</div>
{c && /* prettier-ignore */ <a  x="1">1</a><b   y="2">2 > 1</b>}
{
  // prettier-ignore
  a.map(i => <li   class="x"  >{i}</li>)
}
{f("prettier-ignore", <b   y="2"  >2</b>)}
{f(
  // prettier-ignore
  <a   x="1"  />,
  <ul><li>a   b</li> <li>c</li>   text {x}  more<span>s</span></ul>
)}
{
  // prettier-ignore
  <div   a="1"  >{d && <b   y  />}{ (1, 2) } a<b >x</b>c</div>
}
<p>{a && /* prettier-ignore */ <C   x="1"  >  raw  text  </C>} z</p>
<!-- prettier-ignore -->
{a+   b}
<!-- prettier-ignore-attribute class -->
<div class="a   b"   id="x" />

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
{/* prettier-ignore */}
<pre>x</pre>
<p>
  {/* prettier-ignore */}
  <textarea>a</textarea>
</p>
{/* prettier-ignore */}
<div   a="1"  @click="f( )">x</div>
{c && /* prettier-ignore */ <a  x="1">1</a><b   y="2">2 > 1</b>}
{
  // prettier-ignore
  a.map(i => <li   class="x"  >{i}</li>)
}
{f("prettier-ignore", <b y="2">2</b>)}
{f(
  // prettier-ignore
  <a   x="1"  />,
  <ul>
    <li>a b</li>
    <li>c</li>
    text {x} more<span>s</span>
  </ul>,
)}
{
  // prettier-ignore
  <div   a="1"  >{d && <b   y  />}{ (1, 2) } a<b >x</b>c</div>
}
<p>{a && /* prettier-ignore */ <C   x="1"  >  raw  text  </C>} z</p>
<!-- prettier-ignore -->
{a+   b}
<!-- prettier-ignore-attribute class -->
<div class="a   b" id="x" />

`````
