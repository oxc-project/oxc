# Input

`````svelte
<script module>
  const x = await
    load()
</script>

<script>
  let r = await
    fetch("/x")
  let a = b <!--c
  let c = await(x)
</script>

<svelte:head>
  <script>
    let classic = await
      f()
  </script>
  <script type="module">
    let explicit = await
      f()
  </script>
</svelte:head>

<p>{a <!--b}</p>
{#if a <!--b}<i>x</i>{/if}
<button onclick="let d = await(x)">x</button>

`````

# Output

## `{"svelte":{}}`

`````svelte
<script module>
  const x = await load();
</script>

<script>
  let r = await fetch("/x");
  let a = b < !--c;
  let c = await x;
</script>

<svelte:head>
  <script>
    let classic = await;
    f();
  </script>
  <script type="module">
    let explicit = await f();
  </script>
</svelte:head>

<p>{a < !--b}</p>
{#if a < !--b}<i>x</i>{/if}
<button onclick="let d = await(x)">x</button>

`````
