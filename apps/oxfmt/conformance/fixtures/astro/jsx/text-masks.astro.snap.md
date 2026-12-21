# Input

`````astro
<p>a > b {c}   d {""}</p>
<p>some text <!-- 日本語のコメント --> more text {a} and { b } in a line that is long enough to break here</p>
<p>a<b >x</b>c > d</p>
<div>x > y <p>plain words after</p></div>
<p>text a<!-- c -->b more</p>
<p>a<i >x</i>b{c}</p>
<span>a
<!-- c -->b</span>
<span>a<!-- c -->
<!-- d -->b</span>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<p>
  a > b {c}   d {""}
</p>
<p>
  some text <!-- 日本語のコメント --> more text {a} and {b} in a line that is
  long enough to break here
</p>
<p>a<b>x</b>c > d</p>
<div>
  x > y<p>plain words after</p>
</div>
<p>text a<!-- c -->b more</p>
<p>a<i>x</i>b{c}</p>
<span>
  a
  <!-- c -->b
</span>
<span>
  a<!-- c -->
  <!-- d -->b
</span>

`````
