let key;
const writes = [];
class Base {
  static get value() {
    key = "other";
    return this.initial;
  }
  static set value(v) {
    writes.push(v);
  }
}

key = "value";
class Or extends Base {
  static initial = 0;
  static result = super[key] ||= 1;
}
key = "value";
class And extends Base {
  static initial = 1;
  static result = super[key] &&= 2;
}
key = "value";
class Coalesce extends Base {
  static initial = null;
  static result = super[key] ??= 3;
}
key = "value";
class Skip extends Base {
  static initial = 4;
  static result = super[key] ||= 5;
}

expect([Or.result, And.result, Coalesce.result, Skip.result]).toEqual([1, 2, 3, 4]);
expect(writes).toEqual([1, 2, 3]);
