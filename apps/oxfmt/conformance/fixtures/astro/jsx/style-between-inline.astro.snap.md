# Input

`````astro
<span>a</span> <style>p{color:red}</style> <span>b</span>
<b><i>x</i> <style is:global>p{color:red}</style></b><i>!</i>
<p>a<span><!-- c --> </span>b</p>
<b>hello <style>p{}</style></b><i>w</i>
<p>a<Comp><i>x</i> <!-- c --></Comp>b</p>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<span>a</span>{" "}
<style>
  p {
    color: red;
  }
</style>{" "}
<span>b</span>
<b>
  <i>x</i>
  <style is:global>
    p {
      color: red;
    }
  </style>
</b>
<i>!</i>
<p>
  a
  <span>
    <!-- c -->
  </span>
  b
</p>
<b>
  hello{" "}
  <style>
    p {
    }
  </style>
</b>
<i>w</i>
<p>
  a
  <Comp>
    <i>x</i> <!-- c -->
  </Comp>
  b
</p>

`````
