function check(invoke) {
  let active = false;
  class Item {
    get #value() {
      if (!active) {
        active = true;
        run();
      }
      return 0;
    }
    set #value(value) {
      this.saved = value;
    }
    static object({ x = (pick().#value ||= 1) } = {}) {}
    static array([x = (pick().#value ||= 1)] = []) {}
    static key({ [pick().#value ||= 1]: x } = {}) {}
    static rest(...[x = (pick().#value ||= 1)]) {}
  }
  const first = new Item();
  const second = new Item();
  function pick() {
    return active ? second : first;
  }
  const run = Item[invoke];
  run();
  expect([first.saved, second.saved]).toEqual([1, 1]);
}

check("object");
check("array");
check("key");
check("rest");
