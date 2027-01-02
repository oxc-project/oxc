# Input

`````svelte
<b class="p-4 flex {a}">x</b>
<b class="b {a ? 'p-4 flex' : ''}">x</b>
<b class="b{a ? ' p-4 flex' : ''}">x</b>
<b class="{a ? 'p-4 flex' : ''}">x</b>
<b myClass="p-4 flex {a}">x</b>
<Button class="p-4 flex {a}" />
<b class="b {cn('p-4 flex')}">x</b>

`````

# Output

## `{"svelte":{},"sortTailwindcss":{"attributes":["myClass"],"functions":["cn"]}}`

`````svelte
<b class="p-4 flex {a}">x</b>
<b class="b {a ? 'p-4 flex' : ''}">x</b>
<b class="b{a ? ' p-4 flex' : ''}">x</b>
<b class="{a ? 'p-4 flex' : ''}">x</b>
<b myClass="p-4 flex {a}">x</b>
<Button class="p-4 flex {a}" />
<b class="b {cn('flex p-4')}">x</b>

`````

## `{"svelte":{},"sortTailwindcss":{"attributes":["myClass"],"functions":["cn"],"preserveWhitespace":true}}`

`````svelte
<b class="p-4 flex {a}">x</b>
<b class="b {a ? 'p-4 flex' : ''}">x</b>
<b class="b{a ? ' p-4 flex' : ''}">x</b>
<b class="{a ? 'p-4 flex' : ''}">x</b>
<b myClass="p-4 flex {a}">x</b>
<Button class="p-4 flex {a}" />
<b class="b {cn('flex p-4')}">x</b>

`````
