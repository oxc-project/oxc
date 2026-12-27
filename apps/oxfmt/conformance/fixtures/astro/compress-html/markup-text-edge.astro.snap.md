# Input

`````astro
<p>{<b/> hello }world</p>
<p>{<b/> hello }</p>

`````

# Output

## `{"printWidth":80,"astro":{"compressHTML":"html"}}`

`````astro
<p>{<b /> hello }world</p>
<p>{<b /> hello }</p>

`````
