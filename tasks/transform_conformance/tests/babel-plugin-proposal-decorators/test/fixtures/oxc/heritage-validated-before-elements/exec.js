// The superclass is checked as soon as the heritage is evaluated, before any element
// decorator or computed key is evaluated.
const log = [];
const key = () => { log.push("computed key"); return "k"; };
const dec = () => {};

expect(() => {
  class C extends (log.push("heritage"), 5) {
    @(log.push("decorator expression"), dec) m() {}
    [key()]() {}
  }
}).toThrow(TypeError);
expect(log).toEqual(["heritage"]);

log.length = 0;
const NoPrototype = function () {};
NoPrototype.prototype = 1;
expect(() => {
  class C extends (log.push("heritage"), NoPrototype) {
    @(log.push("decorator expression"), dec) m() {}
  }
}).toThrow(TypeError);
expect(log).toEqual(["heritage"]);

// Valid superclasses, including `null`, still get their elements decorated.
log.length = 0;
class Base {}
class D extends (log.push("heritage"), Base) {
  @(log.push("decorator expression"), dec) m() {}
  [key()]() {}
}
expect(log).toEqual(["heritage", "decorator expression", "computed key"]);
expect(Object.getPrototypeOf(D)).toBe(Base);
class E extends null {
  @dec static m() { return 1; }
}
expect(E.m()).toBe(1);
