<svelte:boundary onerror={(e) => console.error(e)}>
<Child />
{#snippet failed(error, reset)}
<button onclick={reset}>retry</button>
{/snippet}
</svelte:boundary>
<svelte:document onvisibilitychange={handler} />
<svelte:body onmouseenter={enter} />
{#each items, i}<span>{i}</span>{/each}
{#each items as item, i (item.id)}
<span>{i}: {item.name}</span>
{:else}
<p>none</p>
{/each}
{#snippet loooongFunction(a, lot, _of, parameters, that, make, the, lines, _break)}
<p>baz</p>
{/snippet}
