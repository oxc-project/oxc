# Input

`````html
<button (click)="count++;total=count--">Take</button>
<button (click)="--count">Decrement</button>
<button (click)="log( i++ )">Log</button>
<button (click)="a.b[ c ]++">Keyed</button>
<button (click)="(a)++">Parens</button>
<button (click)="x = - -y">Two minuses</button>
<button (click)="x = - --y">Minus decrement</button>
<button (click)="a!++">Non-null as written</button>
<p *ngIf="a-- as c">{{ a++ }}</p>

`````

# Output

## `{}`

`````html
<button (click)="count++; total = count--">Take</button>
<button (click)="--count">Decrement</button>
<button (click)="log(i++)">Log</button>
<button (click)="a.b[c]++">Keyed</button>
<button (click)="a++">Parens</button>
<button (click)="x = -(-y)">Two minuses</button>
<button (click)="x = -(--y)">Minus decrement</button>
<button (click)="a!++">Non-null as written</button>
<p *ngIf="a-- as c">{{ a++ }}</p>

`````
