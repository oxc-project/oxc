# Input

`````astro
<p>{a +}</p>
<p>{  ok  }</p>
<div a={f(1,} b={ ok }>t</div>
<C x={a +} y={  b  } />
<div {...a +} c={ d } />
<ul>{items.map((i) => <li>{i +}</li>)}</ul>

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<p>
  {a +}
</p>
<p>{ok}</p>
<div a={f(1,} b={ok}>
  t
</div>
<C x={a +} y={b} />
<div {...a +} c={d} />
<ul>
  {items.map((i) => (
    <li>
      {i +}
    </li>
  ))}
</ul>

`````
