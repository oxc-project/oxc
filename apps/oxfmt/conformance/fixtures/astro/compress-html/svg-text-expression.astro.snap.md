# Input

`````astro
<svg><text><tspan>1</tspan>{a && <tspan>2<tspan>3</tspan><tspan>4</tspan>5</tspan>}</text></svg>
<svg><text>{a && <><tspan class="long-enough-to-break">1</tspan><tspan class="long-enough-to-break">2</tspan></>}</text></svg>
<svg>{a && <g><rect /><circle /></g>}</svg>

`````

# Output

## `{"printWidth":80,"astro":{"compressHTML":"html"}}`

`````astro
<svg>
  <text>
    <tspan>1</tspan>{a && <tspan>2<tspan>3</tspan><tspan>4</tspan>5</tspan>}
  </text>
</svg>
<svg>
  <text>
    {a && (
      <><tspan class="long-enough-to-break">1</tspan
        ><tspan class="long-enough-to-break">2</tspan></>
    )}
  </text>
</svg>
<svg>
  {a && (
    <g>
      <rect />
      <circle />
    </g>
  )}
</svg>

`````
