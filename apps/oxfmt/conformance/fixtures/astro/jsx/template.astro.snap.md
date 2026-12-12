# Input

`````astro
<p is:raw>a   {  b  }   <i>c</i></p>
{
<div   class="a"   ></div>
}
<div>{   /* c */   }</div>
<Comp></Comp>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<p is:raw>a   {  b  }   <i>c</i></p>
{<div class="a"></div>}
<div>{/* c */}</div>
<Comp></Comp>

`````
