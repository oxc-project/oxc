# Input

`````html
<span class="note" i18n [hidden]="false">The quick brown fox jumps over the lazy dog, then runs back into the forest before sunset.</span>
<span i18n [title]="isOpen ? 'Close' : 'Open'">The quick brown fox jumps over the lazy dog, then runs back into the forest before sunset.</span>
<span class="note" i18n (click)="toggle()">The quick brown fox jumps over the lazy dog, then runs back into the forest before sunset.</span>
<span class="note" i18n [(ngModel)]="value">The quick brown fox jumps over the lazy dog, then runs back into the forest before sunset.</span>
<span class="note" i18n *ngIf="isOpen">The quick brown fox jumps over the lazy dog, then runs back into the forest before sunset.</span>
<span class="note" i18n title="{{ name }}">The quick brown fox jumps over the lazy dog, then runs back into the forest before sunset.</span>
<span class="note" i18n [hidden]="false">Hello world.</span>

`````

# Output

## `{}`

`````html
<span class="note" i18n [hidden]="false"
  >The quick brown fox jumps over the lazy dog, then runs back into the forest before sunset.</span>
<span i18n [title]="isOpen ? 'Close' : 'Open'"
  >The quick brown fox jumps over the lazy dog, then runs back into the forest before sunset.</span>
<span class="note" i18n (click)="toggle()"
  >The quick brown fox jumps over the lazy dog, then runs back into the forest before sunset.</span>
<span class="note" i18n [(ngModel)]="value"
  >The quick brown fox jumps over the lazy dog, then runs back into the forest before sunset.</span>
<span class="note" i18n *ngIf="isOpen"
  >The quick brown fox jumps over the lazy dog, then runs back into the forest before sunset.</span>
<span class="note" i18n title="{{ name }}"
  >The quick brown fox jumps over the lazy dog, then runs back into the forest before sunset.</span>
<span class="note" i18n [hidden]="false">Hello world.</span>

`````
