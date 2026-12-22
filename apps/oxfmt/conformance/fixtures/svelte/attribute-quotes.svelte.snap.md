# Input

`````svelte
<p title='it"s'>x</p>
<p title='say "hi" {a ? "x" : "y"}'>x</p>
<p title="x {a ? "it's" : 'b'}">x</p>
<p class='a"b {c}'>x</p>

`````

# Output

## `{"svelte":{}}`

`````svelte
<p title='it"s'>x</p>
<p title="say &quot;hi&quot; {a ? 'x' : 'y'}">x</p>
<p title="x {a ? 'it\'s' : 'b'}">x</p>
<p class="a&quot;b {c}">x</p>

`````
