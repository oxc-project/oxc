const contexts = new Map();
const dec = (_value, ctx) => {
  contexts.set(ctx.name, ctx);
  return (value) => value;
};

class A {
  @dec id = 1;
  @dec "first-name" = 2;
  @dec "no-value";
  @dec ["computed"] = 3;
  @dec 42 = 4;
  @dec static "static-name" = 5;
}

expect([...contexts.keys()]).toEqual([
  "static-name", "id", "first-name", "no-value", "computed", "42",
]);

const a = new A();
expect(Object.entries(a)).toEqual([
  ["42", 4], ["id", 1], ["first-name", 2], ["no-value", undefined], ["computed", 3],
]);
for (const [name, { access, static: isStatic }] of contexts) {
  const target = isStatic ? A : a;
  expect(access.has(target)).toBe(true);
  expect(access.get(target)).toBe(target[name]);
  access.set(target, "changed");
  expect(target[name]).toBe("changed");
}
