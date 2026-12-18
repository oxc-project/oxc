<div>
  {#if a}
    <Comp />
  {:else}
    <Other />
  {/if}
</div>
<span>{#if a}x{/if}</span>
{#each items as item}{item}{/each}
{#if a}{b}{/if}
{#if c}x{:else}<p>y</p>{/if}
