# Input

`````html
<script type="module">
  const r = await
    fetch("/x")
  let a = b <!--c
</script>
<script>
  let classic = await
    f()
  let d = e <!--f
</script>

`````

# Output

## `{"printWidth":80}`

`````html
<script type="module">
  const r = await fetch("/x");
  let a = b < !--c;
</script>
<script>
  let classic = await;
  f();
  let d = e; <!--f
</script>

`````

## `{"printWidth":100,"htmlWhitespaceSensitivity":"ignore","singleAttributePerLine":true}`

`````html
<script type="module">
  const r = await fetch("/x");
  let a = b < !--c;
</script>
<script>
  let classic = await;
  f();
  let d = e; <!--f
</script>

`````

## `{"printWidth":120,"htmlWhitespaceSensitivity":"strict","bracketSameLine":true}`

`````html
<script type="module">
  const r = await fetch("/x");
  let a = b < !--c;
</script>
<script>
  let classic = await;
  f();
  let d = e; <!--f
</script>

`````
