const written = [];
const object = {
  __proto__: {
    a: "a",
    set b(value) {
      written.push(this, value);
    },
  },
  get a() {
    return async () => super.a;
  },
  set b(value) {
    (async () => {
      super.b = value;
    })();
  },
};

const outer = {
  __proto__: { name: "outer" },
  async method() {
    const inner = {
      __proto__: { name: "inner" },
      get name() {
        return async () => super.name;
      },
    };
    return [super.name, await inner.name()];
  },
};

object.b = "b";
expect(written).toEqual([object, "b"]);

return Promise.all([object.a(), outer.method()]).then(function (results) {
  expect(results).toEqual(["a", ["outer", "inner"]]);
});
