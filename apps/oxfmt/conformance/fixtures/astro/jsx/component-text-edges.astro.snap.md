# Input

`````astro
<Button>
  Code
</Button>
<Comp> a <b>x</b></Comp>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<Button>Code</Button>
<Comp>
  {" "}
  a <b>x</b>
</Comp>

`````
