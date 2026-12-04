# Input

`````astro
{cond && <Component client:load name="a" value="something long enough to break the line" />}
{list.map((item) => <li class="item item-of-list">{item.name} and {item.value}</li>)}
{cond && <><span>a</span><b>long long long long long long long long long long</b></>}
<span class="class">{["long", "long", "long", "long", "long", "long", "long", "long"].join("")}</span>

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
{cond && (
  <><span>a</span><b>long long long long long long long long long long</b></>
)}
<span class="class"
  >{["long", "long", "long", "long", "long", "long", "long", "long"].join(
    "",
  )}</span
>

`````
