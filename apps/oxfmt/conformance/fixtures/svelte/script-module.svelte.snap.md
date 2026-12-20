# Input

`````svelte
<script module>
  let a = b <!--c;
</script>

<script>
  let r = await
    fetch("/x");
</script>

<p>{r}</p>

`````

# Output

## `{"svelte":{}}`

`````svelte
<script module>
  let a = b < !--c;
</script>

<script>
  let r = await fetch("/x");
</script>

<p>{r}</p>

`````
