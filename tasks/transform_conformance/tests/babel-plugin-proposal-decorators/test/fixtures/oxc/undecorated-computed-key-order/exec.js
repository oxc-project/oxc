// An undecorated computed key is converted with ToPropertyKey before the decorator expressions
// of later elements are evaluated, including on the other static/instance side.
const log = [];
const key = (name) => ({ toString() { log.push(`ToPropertyKey(${name})`); return name; } });
const dec = () => { log.push("dec()"); return () => {}; };

class A {
  static [key("a")]() {}
  @(dec()) b() {}
}
expect(log).toEqual(["ToPropertyKey(a)", "dec()"]);
expect(typeof A.a).toBe("function");

log.length = 0;
class B {
  static [(log.push("key expression"), key("a"))]() {}
  get [key("g")]() { return 1; }
  static set [key("s")](v) {}
  @(dec()) b() {}
  [key("after")]() {}
}
expect(log).toEqual([
  "key expression",
  "ToPropertyKey(a)",
  "ToPropertyKey(g)",
  "ToPropertyKey(s)",
  "dec()",
  "ToPropertyKey(after)",
]);
expect(typeof B.a).toBe("function");
expect(new B().g).toBe(1);
expect(typeof Object.getOwnPropertyDescriptor(B, "s").set).toBe("function");
expect(typeof B.prototype.after).toBe("function");
