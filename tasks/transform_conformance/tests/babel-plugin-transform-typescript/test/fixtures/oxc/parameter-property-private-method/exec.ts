const calls: number[] = [];
class Model {
  changed(_value: number) {}
}
Object.defineProperty(Model.prototype, "id", {
  set(value) { this.changed(value); }
});
class User extends Model {
  constructor(public id: number) { super(); }
  changed(value: number) { this.#save(value); }
  #save(value: number) { calls.push(value); }
}
new User(7);
expect(calls).toEqual([7]);
