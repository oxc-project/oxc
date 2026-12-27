<script>
  let a = 1;
</script>
<p a={a} {b} bind:value={value} class:active class:a-b={a} let:item={item} on:click={click}></p>
<style>
  p { color: red; }
</style>
