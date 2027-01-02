const key = "key";
class Outer {
  constructor(key) {}

  inner = class {
    [new.target ?? key] = 42;

    constructor() {
      this.target = new.target;
    }
  };
}

const Inner = new Outer("shadowed").inner;
const instance = new Inner();
expect(instance.key).toBe(42);
expect(instance.target).toBe(Inner);
