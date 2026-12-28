# Input

`````svelte
<script lang="ts"></script>

<p>{(/a/) as any}</p>
<p>{(/a/)!}</p>
<p>{(/a/) satisfies RegExp}</p>

`````

# Output

## `{"svelte":{}}`

`````svelte
<script lang="ts"></script>

<p>{(/a/) as any}</p>
<p>{(/a/)!}</p>
<p>{(/a/) satisfies RegExp}</p>

`````
