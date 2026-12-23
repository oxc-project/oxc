let saved = 0;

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
    saved++;
  }
}
new User(1);
expect(saved).toBe(1);
