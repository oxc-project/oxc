# Input

`````astro
{list.map((x) => <li>{x}</li><li>{x}</li>)}
<p>{<!-- c -->}</p>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
{list.map((x) => (
  <li>{x}</li>
  <li>{x}</li>
))}
<p>{<!-- c -->}</p>

`````
