class Parent {
  id = 1;
  tag(strings, ...values) {
    return [this.id, strings.raw, values];
  }
  call(value) {
    return [this.id, value];
  }
}

Parent.prototype.tag.bind = null;

class Child extends Parent {
  async method() {
    return [super.tag`a${2}b`, super["tag"]`c`, (super.call)(3)];
  }
}

return new Child().method().then((results) => {
  expect(results).toEqual([
    [1, ["a", "b"], [2]],
    [1, ["c"], []],
    [1, 3],
  ]);
});
