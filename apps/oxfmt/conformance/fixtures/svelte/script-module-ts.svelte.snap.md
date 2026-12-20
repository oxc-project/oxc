# Input

`````svelte
<script context="module" lang="ts">
  let a: boolean = b <!--c;
  let n = <number>a;
</script>

<script lang="ts">
  let r: Response = await
    fetch("/x");
</script>

<p>{r}</p>

`````

# Output

## `{"svelte":{}}`

`````svelte
<script context="module" lang="ts">
  let a: boolean = b < !--c;
  let n = <number>a;
</script>

<script lang="ts">
  let r: Response = await fetch("/x");
</script>

<p>{r}</p>

`````
