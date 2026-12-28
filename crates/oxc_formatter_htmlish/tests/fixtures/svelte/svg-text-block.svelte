<svg><text><tspan>1</tspan>{#if a}<tspan>2</tspan>{/if}<tspan>3</tspan></text></svg>
<svg><text>{#if a}<tspan>1</tspan><tspan>2</tspan>{:else}<a href="x">3</a><tspan>4</tspan>{/if}</text></svg>
<svg><text>{#each a as b}{#key b}<tspan>{b}</tspan><tspan>1</tspan>{/key}{/each}</text></svg>
<svg xml:space="preserve">{#if a}<text>  1  <tspan>2  3</tspan></text>{/if}</svg>
<svg><g>{#if a}<rect /><circle />{/if}</g></svg>
