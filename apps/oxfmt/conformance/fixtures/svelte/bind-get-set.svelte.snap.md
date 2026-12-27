# Input

`````svelte
<input bind:value={() => value,   (v) => value = v.toLowerCase()} />
<input bind:value={() => someVeryLongGetterName.withMember.access, (nextValue) => someVeryLongSetterName.withMember.access(nextValue)} />
<input bind:value={(get, set)} />

`````

# Output

## `{"svelte":{}}`

`````svelte
<input bind:value={() => value, (v) => (value = v.toLowerCase())} />
<input
  bind:value={
    () => someVeryLongGetterName.withMember.access,
    (nextValue) => someVeryLongSetterName.withMember.access(nextValue)
  }
/>
<input bind:value={get, set} />

`````
