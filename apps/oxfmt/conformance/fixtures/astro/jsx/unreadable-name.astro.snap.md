# Input

`````astro
<p>a <Foo.bar-baz   a="1">  x  </Foo.bar-baz> b</p>

`````

# Output

## `{"printWidth":80,"astro":{}}`

### Errors

`````
SyntaxError: Identifiers in JSX cannot contain hyphens (1:11)
> 1 | <p>a <Foo.bar-baz   a="1">  x  </Foo.bar-baz> b</p>
    |           ^
  2 |
`````
