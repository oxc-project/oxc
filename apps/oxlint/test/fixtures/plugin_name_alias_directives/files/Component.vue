<template>
  <div>{{ ok }}</div>
</template>
<script setup>
import { ref } from "vue";

const count = ref(0);

// Disabled with the plugin's own name (`vue/...`)
// eslint-disable-next-line vue/no-ref-as-operand
const a = count + 1;

// Disabled with the alias (`vuejs/...`)
// eslint-disable-next-line vuejs/no-ref-as-operand
const b = count + 1;

// Both names match and both are marked as used
// eslint-disable-next-line vue/no-ref-as-operand, vuejs/no-ref-as-operand
const c = count + 1;

// Not disabled
const ok = count + 1;

// Unused directive with the plugin's own name
// eslint-disable-next-line vue/no-ref-as-operand
const safe = count.value + 1;
</script>
