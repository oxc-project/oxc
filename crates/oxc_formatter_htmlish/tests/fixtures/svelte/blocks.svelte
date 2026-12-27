<ul>
{#each items as item, i (item.id)}
<li>{item.name}</li>
{:else}
<li>none</li>
{/each}
</ul>
{#if a}x{:else if b}<p>y</p>{:else}z{/if}
<p>a {#if b}b{/if} c</p>
{#await p}
<span>wait</span>
{:then v}
{v}
{:catch e}
{e.message}
{/await}
{#key k}<p>x</p>{/key}
{#snippet row(item)}<td>{item}</td>{/snippet}
{#if a}{/if}
