<p>Hello {name}! {@html raw} {@render row(a)}</p>
{@const   x = 1}
{@debug a, b}{@debug}
{let y = 2;}
<p>{a}{b}</p>
{#if a}
{   @const x = 43   }
{x}
{/if}
