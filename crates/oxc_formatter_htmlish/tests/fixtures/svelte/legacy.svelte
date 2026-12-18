<script context="module">
export const prerender = true;
</script>

<Comp let:item={item}>
<svelte:fragment slot="header">{item.title}</svelte:fragment>
<slot name="footer" {item}>fallback</slot>
</Comp>
<slot />
