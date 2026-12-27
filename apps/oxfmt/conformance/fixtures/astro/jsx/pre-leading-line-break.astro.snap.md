# Input

`````astro
<pre>
{value}
</pre>
<pre>{value}
</pre>
<div><pre>
{value} and text
</pre></div>
<textarea>
{value}</textarea>
<pre>
{someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdIdentifierName}</pre>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<pre>
{value}
</pre>
<pre
  >{value}
</pre>
<div>
  <pre>
{value} and text
</pre>
</div>
<textarea>
{value}</textarea>
<pre>
{someVeryLongIdentifierName +
  anotherVeryLongIdentifierName +
  thirdIdentifierName}</pre>

`````
