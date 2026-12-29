const classes = [];
const instances = [];
const checks = [];
for (let i = 0; i < 3; i++) {
  class Item {
    static { checks.push(#value in this); }
    static #value = i;
    static { checks.push(#value in this); }
    #field = i;
    #method() { return this.#field; }
    static read() { return this.#value; }
    static hasField(item) { return #field in item; }
    static hasMethod(item) { return #method in item; }
    get() { return this.#method(); }
  }
  classes.push(Item);
  instances.push(new Item());
}

expect(checks).toEqual([false, true, false, true, false, true]);
expect(classes.map(Item => Item.read())).toEqual([0, 1, 2]);
expect(instances.map(item => item.get())).toEqual([0, 1, 2]);
for (const [i, Item] of classes.entries()) {
  for (const [j, item] of instances.entries()) {
    expect(Item.hasField(item)).toBe(i === j);
    expect(Item.hasMethod(item)).toBe(i === j);
  }
}

const expressions = [];
for (const n of [1, 2])
  expressions.push(class {
    static #value = n;
    static read() { return this.#value; }
  });
expect(expressions.map(C => C.read())).toEqual([1, 2]);
