# Input

`````svelte
<p>{a = b}</p>
<p x={a = b} y="x {a = b}" bind:value={a = b}>{@html a = b}</p>
{#if a = b}x{/if}

`````

# Output

## `{"svelte":{}}`

`````svelte
<p>{(a = b)}</p>
<p x={(a = b)} y="x {(a = b)}" bind:value={(a = b)}>{@html (a = b)}</p>
{#if (a = b)}x{/if}

`````
