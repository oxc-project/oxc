# Input

`````html
<div (output)="output()" [input]="input" *ngIf="ngIf" class="style" [(ngModel)]="binding" id="id" other="other" [@inputAnimation]="value" @simpleAnimation #ref></div>
<button aria-label="Save" type="submit" (click)="save()" [disabled]="form.invalid" class="btn">Save</button>
<input [b]="b" // keep
  [a]="a" />

`````

# Output

## `{"sortAttributes":true}`

`````html
<div
  class="style"
  id="id"
  #ref
  *ngIf="ngIf"
  @simpleAnimation
  [@inputAnimation]="value"
  [(ngModel)]="binding"
  [input]="input"
  (output)="output()"
  other="other"
></div>
<button class="btn" [disabled]="form.invalid" (click)="save()" aria-label="Save" type="submit">
  Save
</button>
<input
  [b]="b" // keep
  [a]="a"
/>

`````

## `{"sortAttributes":{"groups":["$ANGULAR","$DEFAULT","^aria-"],"order":"asc"}}`

`````html
<div
  class="style"
  id="id"
  #ref
  *ngIf="ngIf"
  @simpleAnimation
  [@inputAnimation]="value"
  [(ngModel)]="binding"
  [input]="input"
  (output)="output()"
  other="other"
></div>
<button class="btn" [disabled]="form.invalid" (click)="save()" type="submit" aria-label="Save">
  Save
</button>
<input
  [b]="b" // keep
  [a]="a"
/>

`````
