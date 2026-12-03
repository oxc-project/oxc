@Component({
  selector: "app-root",
  template: `<button (click)="save()" class="btn" [disabled]="busy">Save</button>
    <div title="${title}" class="x"></div>`,
})
export class AppComponent {}
