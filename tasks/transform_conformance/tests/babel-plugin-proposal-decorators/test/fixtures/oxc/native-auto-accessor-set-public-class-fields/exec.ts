const log: string[] = [];
const v = <T>(name: string, value: T): T => (log.push(name), value);

class Base {
  set c(value: number) {
    log.push(`set c ${value}`);
  }
}

class FieldBeforeAccessor extends Base {
  b = v("b", 1);
  accessor a = v("a", this.b);
  c = v("c", this.a + 1);
  static accessor s = v("s", 4);
  static t = v("t", this.s + 1);
}

expect(log).toEqual(["s", "t"]);
expect(FieldBeforeAccessor.s).toBe(4);
expect(FieldBeforeAccessor.t).toBe(5);

log.length = 0;
const instance = new FieldBeforeAccessor();
expect(log).toEqual(["b", "a", "c", "set c 2"]);
expect(instance.a).toBe(1);
instance.a = 3;
expect(instance.a).toBe(3);
expect(Object.keys(instance)).toEqual(["b"]);

log.length = 0;
class ComputedKeys {
  [v("k1", "x")] = v("x", 1);
  accessor [v("k2", "y")] = v("y", this.x + 1);
  [v("k3", "z")] = v("z", this.y + 1);
}

expect(log).toEqual(["k1", "k2", "k3"]);
log.length = 0;
const computed = new ComputedKeys();
expect(log).toEqual(["x", "y", "z"]);
expect(computed.y).toBe(2);
expect(computed.z).toBe(3);
expect(Object.keys(computed)).toEqual(["x", "z"]);

class WithConstructor extends Base {
  accessor a = v("a", this.p);
  d = v("d", this.a + 1);
  constructor(public p: number) {
    log.push("before super");
    super();
    log.push("after super");
  }
}

log.length = 0;
const withConstructor = new WithConstructor(5);
expect(log).toEqual(["before super", "a", "d", "after super"]);
expect(withConstructor.a).toBe(5);
expect(withConstructor.d).toBe(6);
