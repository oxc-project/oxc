const original = { method() { return this; } };
let receiver = original;
function key() {
  receiver = null;
  return "method";
}

expect(receiver?.[key()]?.()).toBe(original);
expect(receiver).toBe(null);
expect(receiver?.[key()]?.()).toBe(undefined);
