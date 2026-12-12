# Input

`````astro
<p>{...items}</p>
<p>{...list.map((i) => <b>{i}</b>)}</p>
<p>{/* c */ ...items}</p>
<div {/* c */ ...a} />
<C { ...p } />

`````

# Output

## `{"printWidth":80,"astro":{"compressHTML":"html"}}`

`````astro
<p>{...items}</p>
<p>{...list.map((i) => <b>{i}</b>)}</p>
<p>{/* c */ ...items}</p>
<div {/* c */ ...a} />
<C {...p} />

`````
