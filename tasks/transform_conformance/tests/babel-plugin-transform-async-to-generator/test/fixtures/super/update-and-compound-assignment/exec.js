class Parent {
  current = 3;
  get value() {
    return this.current;
  }
  set value(value) {
    this.current = value;
  }
}

let keys = 0;
const key = () => {
  keys++;
  return "value";
};

class Child extends Parent {
  async method() {
    const results = [];
    results.push(super.value++, this.current);
    results.push(--super.value, this.current);
    results.push(super[key()]--, this.current);
    results.push((super.value += await 10), this.current);
    results.push((super[key()] **= 2), this.current);
    results.push((super.value ??= 1), this.current);
    results.push((super.value &&= 0), this.current);
    results.push((super[key()] ||= 5), this.current);
    return results;
  }

  arrow() {
    return (async () => super.value++)();
  }
}

return (async () => {
  const child = new Child();
  expect(await child.method()).toEqual([3, 4, 3, 3, 3, 2, 12, 12, 144, 144, 144, 144, 0, 0, 5, 5]);
  expect(keys).toBe(3);
  expect(await child.arrow()).toBe(5);
  expect(child.current).toBe(6);
})();
