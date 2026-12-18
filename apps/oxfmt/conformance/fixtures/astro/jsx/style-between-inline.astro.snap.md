# Input

`````astro
<span>a</span> <style>p{color:red}</style> <span>b</span>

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

`````
