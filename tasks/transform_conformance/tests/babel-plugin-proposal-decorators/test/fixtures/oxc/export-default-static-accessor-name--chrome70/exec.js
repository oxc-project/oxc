// An anonymous `export default class` keeps the name "default" when its static auto-accessor
// is lowered together with class fields.
let C;
export default class {
  static accessor x = 1;
  static n = this.name;
  static c = (C = this);
}

expect(C.name).toBe("default");
expect(C.n).toBe("default");
expect(C.x).toBe(1);
