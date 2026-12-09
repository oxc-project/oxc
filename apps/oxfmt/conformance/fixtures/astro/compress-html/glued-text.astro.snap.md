# Input

`````astro
<p>Read the {veryLongFunctionName(argumentNumberOne, argumentNumberTwo, argumentNumberThree)}.</p>
<span>{veryLongFunctionName(argumentNumberOne, argumentNumberTwo, argumentNumberThree)}:</span>
<p>#{veryLongFunctionName(argumentNumberOne, argumentNumberTwo, argumentNumberThree)}#</p>

`````

# Output

## `{"printWidth":80,"astro":{"compressHTML":"html"}}`

`````astro
<p>
  Read the
  {veryLongFunctionName(
    argumentNumberOne,
    argumentNumberTwo,
    argumentNumberThree,
  )}.
</p>
<span
  >{veryLongFunctionName(
    argumentNumberOne,
    argumentNumberTwo,
    argumentNumberThree,
  )}:</span
>
<p>
  #{veryLongFunctionName(
    argumentNumberOne,
    argumentNumberTwo,
    argumentNumberThree,
  )}#
</p>

`````
