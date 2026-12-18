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
{#if x}{@const value = someVeryLongFunctionName(argumentNumberOne, argumentNumberTwo, argumentNumberThree)}{value}{/if}
{#if x}{@const z = y}{b}{/if}
{#if x}{value}{@const value = someVeryLongFunctionName(argumentNumberOne, argumentNumberTwo, argumentNumberThree)}{/if}
