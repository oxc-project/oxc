{#if true}a{@const x = 1}{x}{/if}
<p>t{let q = 1}{q}</p>
<div>lam{@debug v}mu</div>
<div>lam{@debug}mu</div>
{#each items as item}word{@debug item}{item}{/each}
{#if true}some words that run on past the print width of the line here{@const long = compute(a, b)}{long}{/if}
<p>some words that run on past the print width of the line here too{let other = make(a, b)}{other}</p>
