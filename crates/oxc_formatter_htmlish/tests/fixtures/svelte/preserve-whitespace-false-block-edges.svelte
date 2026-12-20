<svelte:options preserveWhitespace={false} />
<p>
  text
</p>
<div> a </div>
<div> <p>x</p> </div>
<p>   </p>
<section>
  <h2>
    title
  </h2>
</section>
<ul>
  {#each items as item} <li> {item} </li> {/each}
</ul>
<section>
  {#if a} <p>y</p> {/if}
</section>
