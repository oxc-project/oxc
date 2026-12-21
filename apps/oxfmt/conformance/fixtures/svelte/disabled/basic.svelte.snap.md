# Input

`````svelte
<script>let count = $state(0);</script>
<p>{count}</p>

`````

# Output

## `{}`

`````svelte
<script>
  let count = $state(0);
</script>

<p>{count}</p>

`````

## `{"svelte":false}`

`````svelte
<script>
  let count = $state(0);
</script>

<p>{count}</p>

`````
