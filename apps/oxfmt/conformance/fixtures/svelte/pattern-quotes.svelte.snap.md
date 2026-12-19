# Input

`````svelte
{#each arr as {  a,b =''}}
  {a}
{/each}

`````

# Output

## `{"svelte":{}}`

`````svelte
{#each arr as { a, b = "" }}
  {a}
{/each}

`````
