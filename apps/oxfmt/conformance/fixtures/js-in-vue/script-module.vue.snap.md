# Input

`````vue
<script>
const r = await
  fetch("/x")
let a = b <!--c
</script>

<script setup>
const s = await
  fetch("/y")
</script>

<template>
  <p>{{ a <!--b }}</p>
</template>

`````

# Output

## `{"printWidth":80}`

`````vue
<script>
const r = await fetch("/x");
let a = b < !--c;
</script>

<script setup>
const s = await fetch("/y");
</script>

<template>
  <p>{{ a <!--b }}</p>
</template>

`````

## `{"printWidth":100,"vueIndentScriptAndStyle":true,"singleQuote":true,"semi":false}`

`````vue
<script>
  const r = await fetch('/x')
  let a = b < !--c
</script>

<script setup>
  const s = await fetch('/y')
</script>

<template>
  <p>{{ a <!--b }}</p>
</template>

`````
