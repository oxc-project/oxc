# Input

`````vue
<script setup>
const r = await
  fetch("/x");
let a = b <!--c;
</script>

<template>
  <p>{{ r }}</p>
</template>

`````

# Output

## `{"printWidth":80}`

`````vue
<script setup>
const r = await fetch("/x");
let a = b < !--c;
</script>

<template>
  <p>{{ r }}</p>
</template>

`````

## `{"printWidth":100,"vueIndentScriptAndStyle":true,"singleQuote":true,"semi":false}`

`````vue
<script setup>
  const r = await fetch('/x')
  let a = b < !--c
</script>

<template>
  <p>{{ r }}</p>
</template>

`````
