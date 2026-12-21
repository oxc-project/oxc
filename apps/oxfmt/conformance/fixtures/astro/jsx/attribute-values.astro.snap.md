# Input

`````astro
<div style="color:red" onclick="f( )" class="  a   b
		c  ">x</div>
<Card style="color:red" />
<my-el class="  a   b  " data-x="  y  ">x</my-el>
<my-el class='x " y'>x</my-el>
<my-el class="a\
b  c">x</my-el>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<div style="color: red" onclick="f()" class="a b c">
  x
</div>
<Card style="color:red" />
<my-el class="a b" data-x="  y  ">x</my-el>
<my-el class='x " y'>x</my-el>
<my-el
  class="a\
b  c"
>x</my-el>

`````
