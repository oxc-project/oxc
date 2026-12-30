class Other {
  static current = 1;
  static get value() {
    return this.current;
  }
  static set value(value) {
    this.current = value;
  }
}

class Child {
  async method() {
    class Nested extends Other {
      static before = super.value++;
      static after = super.value;
    }
    const object = {
      __proto__: { value: 5 },
      get next() {
        return super.value++;
      },
    };
    return [Nested.before, Nested.after, object.next, object.value];
  }
}

return new Child().method().then((results) => {
  expect(results).toEqual([1, 2, 5, 6]);
});
