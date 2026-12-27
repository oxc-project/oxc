const base = { inherited: 1 };
const source = { x: 2 };
const result = { ...source, __proto__: base };
expect(Object.getPrototypeOf(result)).toBe(base);
expect(result.inherited).toBe(1);
expect(result.x).toBe(2);

const log = [];
const mixed = {
  ...{ get x() { return log.push("spread"); } },
  get value() { return super.inherited; },
  a: log.push("a"),
  "__proto__": (log.push("proto"), base),
  b: log.push("b"),
  set value(v) { this.saved = v; },
  ...{ c: log.push("rest") },
};
expect(log).toEqual(["spread", "a", "proto", "b", "rest"]);
expect(Object.getPrototypeOf(mixed)).toBe(base);
expect(mixed.value).toBe(1);
mixed.value = 3;
expect(mixed.saved).toBe(3);
expect(mixed.c).toBe(5);

expect(Object.getPrototypeOf({ ...source, __proto__: null })).toBeNull();
expect(Object.getPrototypeOf({ ...source, __proto__: 42 })).toBe(Object.prototype);
const between = { ...source, __proto__: base, ...{ y: 3 } };
expect(Object.getPrototypeOf(between)).toBe(base);
expect(between.y).toBe(3);

const __proto__ = base;
expect(Object.hasOwn({ ...source, __proto__ }, "__proto__")).toBe(true);
expect(Object.hasOwn({ ...source, ["__proto__"]: base }, "__proto__")).toBe(true);
expect({ ...source, __proto__() { return 1; } }.__proto__()).toBe(1);
