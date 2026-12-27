<svelte:options preserveWhitespace />
<section>{#if a}<b>y</b>{/if}</section>
<section>{#if a} y {/if}</section>
<span>{#each xs as x}<i>{x}</i>{/each}</span>
<div>{#if a}<b>y</b>{:else}<i>n</i>{/if}</div>
<div>{#await p}<b>w</b>{:then v}<i>{v}</i>{/await}</div>
<div>{#key k}<b>y</b>{/key}</div>
<Card>{#if a}<b>y</b>{/if}</Card>
<div>text {#if a}<b>y</b>{/if}</div>
<div>{#if a}<b>y</b>{/if} text</div>
<div>{#if a}
  <b>y</b>
{/if}</div>
<section> {#if a}<b>y</b>{/if} </section>
<section>{#if a}aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa{/if}</section>
<p>a{#if ok} {:else}<div>z</div>{/if}b</p>
<p>a{#if ok} {:else}{#snippet s()}x{/snippet}<div>{@render s()}</div>z{/if}b</p>
