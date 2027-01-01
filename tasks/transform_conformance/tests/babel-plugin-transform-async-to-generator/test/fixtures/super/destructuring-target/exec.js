class Parent {
  set value(value) {
    this.log.push(["value", value]);
  }
  set rest(value) {
    this.log.push(["rest", value]);
  }
}

const key = () => "value";

class Child extends Parent {
  log = [];
  async method() {
    [super.value, super[key()] = 2] = [1];
    ({ value: super.value, ...super.rest } = { value: 3, other: 4 });
    for (super.value of [5]);
    for (super[key()] in { six: 6 });
    return this.log;
  }
}

return new Child().method().then((log) => {
  expect(log).toEqual([
    ["value", 1],
    ["value", 2],
    ["value", 3],
    ["rest", { other: 4 }],
    ["value", 5],
    ["value", "six"],
  ]);
});
