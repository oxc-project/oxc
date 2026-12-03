# Input

`````ts
@Component({
  selector: "app-root",
  template: `<button (click)="save()" class="btn" [disabled]="busy">Save</button>
    <div title="${title}" class="x"></div>`,
})
export class AppComponent {}

`````

# Output

## `{"sortAttributes":true}`

`````ts
@Component({
  selector: "app-root",
  template: `<button class="btn" [disabled]="busy" (click)="save()">Save</button>
    <div title="${title}" class="x"></div>`,
})
export class AppComponent {}

`````

## `{"sortAttributes":{"groups":["$ANGULAR","$DEFAULT","^aria-"],"order":"asc"}}`

`````ts
@Component({
  selector: "app-root",
  template: `<button class="btn" [disabled]="busy" (click)="save()">Save</button>
    <div title="${title}" class="x"></div>`,
})
export class AppComponent {}

`````
