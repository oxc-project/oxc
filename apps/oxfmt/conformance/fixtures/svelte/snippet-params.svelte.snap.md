# Input

`````svelte
<script lang="ts"></script>

<div>
{#snippet loooongFunction(a, lot, _of, parameters, that, make, the, lines, _break)}
<p>baz</p>
{/snippet}
</div>
{#snippet row<T extends { id: string; label: string; description: string }, K extends keyof T>(item: T, key: K, index: number)}x{/snippet}
{#snippet c(a, // c
b)}x{/snippet}
{#snippet e(...rest)}x{/snippet}
{#snippet f(/* c */)}x{/snippet}
{#snippet g(// c
)}x{/snippet}
{#snippet h(aVeryLongParameterName, anotherVeryLongParameterName, yetAnotherLongOne, ...restOfTheParameters)}x{/snippet}
{#snippet child({ props, open, close, toggle, someOtherLongProperty, yetAnotherOne, andOneMore, andTheLastOne })}x{/snippet}
{#snippet d(a, b // c
)}x{/snippet}
{#snippet typed<TTTTTTTTTTTTTTTTTTTTTTTTTTTTTT extends { id: string; label: string }, K extends keyof T // c
>(item: T)}x{/snippet}

`````

# Output

## `{"svelte":{}}`

`````svelte
<script lang="ts"></script>

<div>
  {#snippet loooongFunction(a, lot, _of, parameters, that, make, the, lines, _break)}
    <p>baz</p>
  {/snippet}
</div>
{#snippet row<T extends { id: string; label: string; description: string }, K extends keyof T>(
  item: T,
  key: K,
  index: number,
)}
  x
{/snippet}
{#snippet c(
  a, // c
  b,
)}
  x
{/snippet}
{#snippet e(...rest)}x{/snippet}
{#snippet f(/* c */)}x{/snippet}
{#snippet g(
  // c
)}
  x
{/snippet}
{#snippet h(
  aVeryLongParameterName,
  anotherVeryLongParameterName,
  yetAnotherLongOne,
  ...restOfTheParameters
)}
  x
{/snippet}
{#snippet child({
  props,
  open,
  close,
  toggle,
  someOtherLongProperty,
  yetAnotherOne,
  andOneMore,
  andTheLastOne,
})}
  x
{/snippet}
{#snippet d(
  a,
  b, // c
)}
  x
{/snippet}
{#snippet typed<
  TTTTTTTTTTTTTTTTTTTTTTTTTTTTTT extends { id: string; label: string },
  K extends keyof T // c
>(item: T)}
  x
{/snippet}

`````
