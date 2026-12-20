# Input

`````vue
<script lang="ts">
let a = b <!--c;
let n = <number>a;
</script>

<script setup lang="ts">
const r = await
  fetch("/x");
</script>

<template>
  <p>{{ r }}</p>
</template>

`````

# Output

## `{"printWidth":80}`

`````vue
<script lang="ts">
let a = b < !--c;
let n = <number>a;
</script>

<script setup lang="ts">
const r = await fetch("/x");
</script>

<template>
  <p>{{ r }}</p>
</template>

`````

## `{"printWidth":100,"vueIndentScriptAndStyle":true,"singleQuote":true,"semi":false}`

`````vue
<script lang="ts">
  let a = b < !--c
  let n = <number>a
</script>

<script setup lang="ts">
  const r = await fetch('/x')
</script>

<template>
  <p>{{ r }}</p>
</template>

`````
