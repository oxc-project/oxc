# Input

`````astro
<pre x-text="count">{ initialCount }</pre>
<pre class="class">{someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdIdentifier}</pre>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<pre x-text="count">{initialCount}</pre>
<pre class="class">{
  someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdIdentifier
}</pre>

`````
