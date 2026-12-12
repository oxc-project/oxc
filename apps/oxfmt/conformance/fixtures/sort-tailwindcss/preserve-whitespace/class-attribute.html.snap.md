# Input

`````html
<div class="  p-4   flex
    m-2 "></div>
<div class="p-4 flex">x</div>

`````

# Output

## `{"sortTailwindcss":{"preserveWhitespace":true}}`

`````html
<div
  class="  m-2   flex
    p-4 "
></div>
<div class="flex p-4">x</div>

`````

## `{"sortTailwindcss":{}}`

`````html
<div class="m-2 flex p-4"></div>
<div class="flex p-4">x</div>

`````
