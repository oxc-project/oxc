# Input

`````astro
<Card a="&quot;x&quot;" b='&apos;y&apos;' c=x&quot;y d="&#34;z&#34;" e='w' />
<div a="&quot;x&quot;" e='w'></div>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<Card a="&quot;x&quot;" b="&apos;y&apos;" c="x&quot;y" d="&#34;z&#34;" e="w" />
<div a='"x"' e="w"></div>

`````
