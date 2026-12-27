# Input

`````html
<p [x]="items[0] = (value | normalize)"></p>
<p [x]="items[0] = items[1] = (value | normalize)"></p>
<p [x]="f(items[0] = (value | normalize))"></p>

`````

# Output

## `{}`

`````html
<p [x]="items[0] = (value | normalize)"></p>
<p [x]="items[0] = items[1] = (value | normalize)"></p>
<p [x]="f((items[0] = (value | normalize)))"></p>

`````
