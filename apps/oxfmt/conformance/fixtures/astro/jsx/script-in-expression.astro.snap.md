# Input

`````astro
{c && <script is:inline>foo()</script>}

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
{c && (
  <script is:inline>
    foo();
  </script>
)}

`````
