class Model {
  id?: number;
  changed() {}
}
Object.defineProperty(Model.prototype, "id", {
  set() {
    this.changed();
  },
});

class User extends Model {
  constructor(public override id: number) {
    super();
  }
  override changed() {
    this.#save();
  }
  #save() {
    console.log("saved");
  }
}
new User(1);
