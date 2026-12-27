# Input

`````svelte
<script>let   count=$state(0);</script>
{#if   count>1}<p>clicks: {  count*2 }</p>{/if}
<style>p{color:red;}</style>

`````

# Output

## `{"embeddedLanguageFormatting":"off"}`

`````svelte
<script>let   count=$state(0);</script>

{#if count > 1}<p>clicks: {count * 2}</p>{/if}

<style>p{color:red;}</style>

`````
