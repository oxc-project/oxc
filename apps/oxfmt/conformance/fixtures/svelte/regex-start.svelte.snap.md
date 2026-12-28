# Input

`````svelte
<p>{(/a/).source}</p>
<p>{(/a+/g).test(a) ? 'yes'  :  "no"}</p>
<p title={(/a/).test(a)}>x</p>
<span>{(/a/.test(someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdIdentifier))}</span>
{#if (/a/).test(a)}x{/if}
<p>{ ((/a/)) + b }</p>
<p>{x(/a/)}</p>
<p>{@html (/a/).source}</p>
<p>x {@render (/a/).test(a)} y</p>
<p>{(/a/)}</p>
<p>{(/a/, b)}</p>
<p>{(/a/) || b}</p>
<p>{(/a/)`x`}</p>
<p>{(/a/)?.source}</p>
<p>{/* c */ (/a/).source}</p>
<p>{/** @type {RegExp} */ (/a/)}</p>
<p>{(() => { /a/.test(x); })()}</p>
<p title="x {(/a/).source}" {...(/a/).exec(a)}>x</p>

`````

# Output

## `{"svelte":{}}`

`````svelte
<p>{(/a/).source}</p>
<p>{(/a+/g).test(a) ? "yes" : "no"}</p>
<p title={/a/.test(a)}>x</p>
<span>
  {(/a/).test(someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdIdentifier)}
</span>
{#if /a/.test(a)}x{/if}
<p>{(/a/) + b}</p>
<p>{x(/a/)}</p>
<p>{@html /a/.source}</p>
<p>x {@render /a/.test(a)} y</p>
<p>{(/a/)}</p>
<p>{(/a/, b)}</p>
<p>{(/a/) || b}</p>
<p>{(/a/)`x`}</p>
<p>{(/a/)?.source}</p>
<p>{/* c */ /a/.source}</p>
<p>{/** @type {RegExp} */ (/a/)}</p>
<p>
  {(() => {
    /a/.test(x);
  })()}
</p>
<p title="x {/a/.source}" {.../a/.exec(a)}>x</p>

`````
