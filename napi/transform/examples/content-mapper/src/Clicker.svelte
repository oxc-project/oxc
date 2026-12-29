<script lang="ts">
  let { step = 1 }: { step?: number } = $props();
  let count = $state<number>(0);

  function increment(event: MouseEvent): void {
    count += step;
  }
</script>

<button onclick={increment}>😀 {(count as number) * 2}</button>

<style>
  button {
    color: teal;
  }
</style>
