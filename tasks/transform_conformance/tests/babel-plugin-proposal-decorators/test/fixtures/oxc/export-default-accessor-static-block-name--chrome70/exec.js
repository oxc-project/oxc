// An anonymous `export default class` keeps the name "default" when its auto-accessor and
// static block are lowered together with class fields.
let C;
export default class {
  accessor x = 1;
  static {
    this.n = this.name;
    C = this;
  }
}

expect(C.name).toBe("default");
expect(C.n).toBe("default");
expect(new C().x).toBe(1);
