# Input

`````astro
<p>{a, b}</p>
<C x={a, b} />
<i x={a, b} {...a, b}></i>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<p>{(a, b)}</p>
<C x={(a, b)} />
<i x={(a, b)} {...(a, b)}></i>

`````
