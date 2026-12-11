# Input

`````astro
<div a={a} {b} c={d} />
<Card a={a} {b} />

`````

# Output

## `{"printWidth":80,"astro":{"allowShorthand":true}}`

`````astro
<div {a} {b} c={d} />
<Card {a} {b} />

`````

## `{"printWidth":80,"astro":{"allowShorthand":false}}`

`````astro
<div a={a} b={b} c={d} />
<Card a={a} b={b} />

`````
