<script context="module">
export const prerender = true;
</script>

<Comp let:item={item}>
<svelte:fragment slot="header">{item.title}</svelte:fragment>
<slot name="footer" {item}>fallback</slot>
</Comp>
<slot />

<template lang="pug">
    h1 My Title
    div
        p Hey {name}
</template>
<template type="text/pug">
    +if('foo')
        bar
</template>

<template lang="en"><p>{a}</p></template>
