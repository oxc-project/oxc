# Input

`````astro
<Card a="&quot;x&quot;" b='&apos;y&apos;' c=x&quot;y e="w" f="it's" />

`````

# Output

## `{"printWidth":80,"jsxSingleQuote":true}`

`````astro
<Card a='&quot;x&quot;' b='&apos;y&apos;' c='x&quot;y' e='w' f="it's" />

`````

## `{"printWidth":80}`

`````astro
<Card a="&quot;x&quot;" b="&apos;y&apos;" c="x&quot;y" e="w" f="it's" />

`````
