# Input

`````astro
{cond && <Component client:load name="a" value="something long enough to break the line" />}
{list.map((item) => <li class="item item-of-list">{item.name} and {item.value}</li>)}

`````

# Output

## `{"printWidth":80,"astro":{"compressHTML":"html"}}`

`````astro
{cond && (
  <Component
    client:load
    name="a"
    value="something long enough to break the line"
  />
)}
{list.map((item) => <li class="item item-of-list">
  {item.name} and {item.value}
</li>)}

`````
