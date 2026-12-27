# Input

`````astro
{cond && <Component client:load name="a" value="something long enough to break the line" />}
{list.map((item) => <li class="item item-of-list">{item.name} and {item.value}</li>)}
{cond && <><span>a</span><b>long long long long long long long long long long</b></>}
<span class="class">{["long", "long", "long", "long", "long", "long", "long", "long"].join("")}</span>
{list.map((item) => { const name = item.name; return <li class="item item-of-list item-of-a-long-list">{name} and {item.value}</li> })}
{themes.map((t, i) => <>{i > 0 && ", "}<a href={`/themes/${i}/`}>{t}</a></>)}
{themes.map((t, i) => <>{i > 0 && ", "}<a href={`/themes/${i}/long-long-long-long-long-long`}>{t}</a></>)}
{list.map((x) => <li>{x}</li>)}
{cond && <b>x</b>}
{list.map((item) => { return <li>{item}</li> })}
{cond ? <li class="item item-of-list">{item.name} and {item.value}</li> : <li>none at all</li>}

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
{list.map((item) => (
  <li class="item item-of-list">{item.name} and {item.value}</li>
))}
{cond && (
  <><span>a</span><b>long long long long long long long long long long</b></>
)}
<span class="class">{
  ["long", "long", "long", "long", "long", "long", "long", "long"].join("")
}</span>
{list.map((item) => {
  const name = item.name;
  return (
    <li class="item item-of-list item-of-a-long-list">
      {name} and {item.value}
    </li>
  );
})}
{themes.map((t, i) => (
  <>{i > 0 && ", "}<a href={`/themes/${i}/`}>{t}</a></>
))}
{themes.map((t, i) => (
  <>{i > 0 && ", "}<a href={`/themes/${i}/long-long-long-long-long-long`}>{
      t
    }</a></>
))}
{list.map((x) => (
  <li>{x}</li>
))}
{cond && <b>x</b>}
{list.map((item) => {
  return <li>{item}</li>;
})}
{cond ? (
  <li class="item item-of-list">{item.name} and {item.value}</li>
) : (
  <li>none at all</li>
)}

`````
