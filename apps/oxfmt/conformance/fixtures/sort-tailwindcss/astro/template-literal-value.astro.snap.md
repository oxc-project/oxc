# Input

`````astro
<b class=`p-4 flex`>x</b>
<b class=`p-4 flex ${a}`>x</b>
<b class=`b${a ? " p-4 flex" : ""}`>x</b>
<b class:list=`p-4 flex`>x</b>
<b myClassProp=`p-4 flex`>x</b>

`````

# Output

## `{"sortTailwindcss":{"attributes":["myClassProp"]},"astro":{}}`

`````astro
<b class=`p-4 flex`>x</b>
<b class=`p-4 flex ${a}`>x</b>
<b class=`b${a ? " p-4 flex" : ""}`>x</b>
<b class:list=`p-4 flex`>x</b>
<b myClassProp=`p-4 flex`>x</b>

`````

## `{"sortTailwindcss":{"attributes":["myClassProp"]},"astro":{"compressHTML":"html"}}`

`````astro
<b class=`p-4 flex`>x</b>
<b class=`p-4 flex ${a}`>x</b>
<b class=`b${a ? " p-4 flex" : ""}`>x</b>
<b class:list=`p-4 flex`>x</b>
<b myClassProp=`p-4 flex`>x</b>

`````
