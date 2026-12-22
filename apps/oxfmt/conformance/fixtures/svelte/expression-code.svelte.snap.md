# Input

`````svelte
<input class:breaks={"some really long condition check happening here, longer than the line" ? true : false} />
<a href="https://example.com" id="myLink" title="Go to this example website, which is long">{linkText}</a>

`````

# Output

## `{"svelte":{}}`

`````svelte
<input
  class:breaks={
    "some really long condition check happening here, longer than the line" ? true : false
  }
/>
<a href="https://example.com" id="myLink" title="Go to this example website, which is long">
  {linkText}
</a>

`````
