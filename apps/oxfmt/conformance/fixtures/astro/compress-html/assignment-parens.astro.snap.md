# Input

`````astro
<p>{a = b}</p>
<p>text {a = b} text</p>
<p x={a = b}>x</p>
<Comp x={a = b} />
<p {...a = b} />
<p>{someVeryLongAssignmentTarget = anotherVeryLongValueExpression + yetAnotherOne}</p>
<p>text {someVeryLongAssignmentTarget = anotherVeryLongValueExpression + yetAnother} text</p>
<p>{x = <b>y</b>}</p>

`````

# Output

## `{"printWidth":80,"astro":{"compressHTML":"html"}}`

`````astro
<p>{(a = b)}</p>
<p>text {(a = b)} text</p>
<p x={(a = b)}>x</p>
<Comp x={(a = b)} />
<p {...(a = b)} />
<p>
  {
    (someVeryLongAssignmentTarget =
      anotherVeryLongValueExpression + yetAnotherOne)
  }
</p>
<p>
  text
  {(someVeryLongAssignmentTarget = anotherVeryLongValueExpression + yetAnother)}
  text
</p>
<p>{(x = <b>y</b>)}</p>

`````
