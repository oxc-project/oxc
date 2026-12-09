// An anonymous `export default class` with only member decorators is named "default", before
// its static initializers run.
const d = () => {};
let C;
export default class {
  @d m() {}
  static n = this.name;
  static c = (C = this);
}

expect(C.name).toBe("default");
expect(C.n).toBe("default");
