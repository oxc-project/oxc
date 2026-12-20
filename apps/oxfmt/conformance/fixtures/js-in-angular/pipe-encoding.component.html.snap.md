# Input

`````html
<p [x]="a|default:b+1"></p>
<p [x]="a|p:x<y:z>(t)"></p>
<p [x]="a | p: foo, bar"></p>
<p [x]="x ? y : z | ~'Foo'(q)"></p>
<p [x]="a |p:b+1"></p>
<p>{{ f(1, /* a */) }}</p>
<p>{{ [1, /* a */] }}</p>
<p>{{ a | p: /* c */ }}</p>

`````

# Output

## `{}`

`````html
<p [x]="a | default: b + 1"></p>
<p [x]="a | p: x < y : z > t"></p>
<p [x]="a | p: foo, bar"></p>
<p [x]="x ? y : z | ~'Foo'(q)"></p>
<p [x]="a | p: b + 1"></p>
<p>{{ f(1, /* a */) }}</p>
<p>{{ [1, /* a */] }}</p>
<p>{{ a | p: /* c */ }}</p>

`````
