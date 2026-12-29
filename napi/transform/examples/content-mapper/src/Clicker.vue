<script setup lang="ts">
import { ref } from "vue";

const { step = 1 } = defineProps<{ step?: number }>();
const count = ref<number>(0);

function increment(event: MouseEvent): void {
  count.value += step;
}
</script>

<template>
  <button @click="increment">😀 {{ (count as number) * 2 }}</button>
</template>

<style scoped>
button {
  color: teal;
}
</style>
