const log: string[] = [];
const v = <T>(name: string, value: T): T => (log.push(name), value);

class FieldBeforeAccessor {
  c = v("c", 1);
  accessor a = v("a", this.c);
  e = v("e", this.a + 1);
}

const fieldBefore = new FieldBeforeAccessor();
expect(log).toEqual(["c", "a", "e"]);
expect(fieldBefore.a).toBe(1);
expect(fieldBefore.e).toBe(2);
fieldBefore.a = 3;
expect(fieldBefore.a).toBe(3);
expect(Object.keys(fieldBefore)).toEqual(["c", "e"]);

class Base {
  set c(value: number) {
    log.push(`set c ${value}`);
  }
}

class Derived extends Base {
  accessor a = v("a", 1);
  c = v("c", this.a + 1);
}

log.length = 0;
const derived = new Derived();
expect(log).toEqual(["a", "c", "set c 2"]);
expect(derived.a).toBe(1);
expect(Object.keys(derived)).toEqual([]);

class WithConstructor extends Base {
  accessor a = v("a", this.p);
  d = v("d", this.a + 1);
  constructor(public p: number) {
    log.push("before super");
    super();
    log.push("after super");
  }
}

log.length = 0;
const withConstructor = new WithConstructor(5);
expect(log).toEqual(["before super", "a", "d", "after super"]);
expect(withConstructor.a).toBe(5);
expect(withConstructor.d).toBe(6);

const symbol = Symbol("s");

class Names {
  accessor arrow = () => {};
  accessor fn = function () {};
  accessor cls = class {};
  accessor staticField = class {
    static seen = this.name;
  };
  accessor staticBlock = class {
    static seen: string;
    static {
      this.seen = this.name;
    }
  };
  accessor ownName = class {
    static name() {}
  };
  accessor [symbol] = () => {};
  accessor 1 = () => {};
  accessor cast = (() => {}) as () => void;
  accessor castClass = class {} satisfies object;
  accessor named = function inner() {};
  accessor namedClass = class Inner {};
  x = 1;
}

const names = new Names();
expect(names.arrow.name).toBe("arrow");
expect(names.fn.name).toBe("fn");
expect(names.cls.name).toBe("cls");
expect(names.staticField.seen).toBe("staticField");
expect(names.staticBlock.seen).toBe("staticBlock");
expect(typeof names.ownName.name).toBe("function");
expect(names[symbol].name).toBe("[s]");
expect(names[1].name).toBe("1");
expect(names.cast.name).toBe("cast");
expect(names.castClass.name).toBe("castClass");
expect(names.named.name).toBe("inner");
expect(names.namedClass.name).toBe("Inner");

const key = { toString: () => "k" };
const ThisKey = function (this: object) {
  return class {
    accessor [this] = () => {};
    x = 1;
    toString(): string {
      throw new Error("the key is the outer `this`");
    }
  };
}.call(key);

expect(typeof new ThisKey().k).toBe("function");
