# Input

`````html
<script type="module">
  const r = await
    fetch("/x");
  let a = b <!--c;
</script>
<script>
  let d = e <!--f;
  let g = await
    h;
</script>
<script type="text/javascript">
  let i = j <!--k;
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
  let d = e; <!--f;
  let g = await;
  h;
</script>
<script type="text/javascript">
  let i = j; <!--k;
</script>

`````

## `{"printWidth":100,"htmlWhitespaceSensitivity":"ignore","singleAttributePerLine":true}`

`````html
<script type="module">
  const r = await fetch("/x");
  let a = b < !--c;
</script>
<script>
  let d = e; <!--f;
  let g = await;
  h;
</script>
<script type="text/javascript">
  let i = j; <!--k;
</script>

`````

## `{"printWidth":120,"htmlWhitespaceSensitivity":"strict","bracketSameLine":true}`

`````html
<script type="module">
  const r = await fetch("/x");
  let a = b < !--c;
</script>
<script>
  let d = e; <!--f;
  let g = await;
  h;
</script>
<script type="text/javascript">
  let i = j; <!--k;
</script>

`````
