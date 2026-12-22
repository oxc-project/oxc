const x = 42;
let defaults = 0;
class C {
  field = x;
  constructor(x, obj) {
    ({ x = ++defaults } = obj);
    this.value = x;
    ({ x } = obj);
    this.plain = x;
  }
}

const instance = new C(0, { x: 7 });
expect(instance.field).toBe(42);
expect(instance.value).toBe(7);
expect(instance.plain).toBe(7);
expect(defaults).toBe(0);
expect(new C(0, {}).value).toBe(1);
expect(defaults).toBe(1);
