# Input

`````svelte
<script lang="ts" generics="T extends   Record<string, 'a' | 'b'>,K extends keyof T">
  let { items, key }: { items: T[]; key: K } = $props();
</script>

<script lang="ts" generics="T extends { id: string; label: string; description?: string }, K extends keyof T = 'id'">
</script>

`````

# Output

## `{"svelte":{}}`

`````svelte
<script lang="ts" generics="T extends Record<string, 'a' | 'b'>, K extends keyof T">
  let { items, key }: { items: T[]; key: K } = $props();
</script>

<script
  lang="ts"
  generics="T extends { id: string; label: string; description?: string }, K extends keyof T = 'id'"
></script>

`````
