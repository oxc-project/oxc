# Input

`````vue
<template>
  <div class="  p-4   flex
      m-2 "></div>
  <div class="p-4 flex">x</div>
</template>

`````

# Output

## `{"sortTailwindcss":{"preserveWhitespace":true}}`

`````vue
<template>
  <div
    class="  m-2   flex
      p-4 "
  ></div>
  <div class="flex p-4">x</div>
</template>

`````

## `{"sortTailwindcss":{}}`

`````vue
<template>
  <div class="m-2 flex p-4"></div>
  <div class="flex p-4">x</div>
</template>

`````
