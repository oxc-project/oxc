<script lang="ts">
  interface Props {
    count: number;
    onchange?: (count: number) => void;
  }

  let { count, onchange }: Props = $props();
</script>

<button onclick={() => onchange?.(count + 1)}>{count}</button>
