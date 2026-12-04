# Input

`````astro
<div style="color:red" onclick="f( )" class="  a   b
		c  ">x</div>
<Card style="color:red" />

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<div
  style="color:red"
  onclick="f( )"
  class="a b
		c"
>
  x
</div>
<Card style="color:red" />

`````
