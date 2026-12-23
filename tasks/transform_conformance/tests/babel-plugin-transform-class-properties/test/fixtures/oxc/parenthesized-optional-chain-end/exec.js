let calls = [];
function record(name, value) {
  calls.push(name);
  return value;
}

class C {
  #o = {
    x: 1,
    get inner() {
      return record("receiver", this);
    },
    m() {
      return this;
    },
  };

  get object() {
    return this.#o;
  }

  call(base, key) {
    return ((record("base", base)?.#o.inner[record("key", key)]))?.(record("argument"));
  }

  required(base) {
    return (base?.#o.m)();
  }

  remove(base) {
    return delete ((record("base", base)?.#o[record("key", "x")]));
  }
}

const c = new C();
expect(c.call(null, "m")).toBeUndefined();
expect(calls).toEqual(["base"]);
calls = [];
expect(c.call(c, "missing")).toBeUndefined();
expect(calls).toEqual(["base", "receiver", "key"]);
calls = [];
expect(() => c.call(c, "x")).toThrow(TypeError);
expect(calls).toEqual(["base", "receiver", "key", "argument"]);
calls = [];
c.object.m.bind = null;
expect(c.call(c, "m")).toBe(c.object);
expect(calls).toEqual(["base", "receiver", "key", "argument"]);
expect(c.required(c)).toBe(c.object);
expect(() => c.required(null)).toThrow(TypeError);

calls = [];
expect(c.remove(undefined)).toBe(true);
expect(calls).toEqual(["base"]);
expect(c.object).toHaveProperty("x");
calls = [];
expect(c.remove(c)).toBe(true);
expect(calls).toEqual(["base", "key"]);
expect(c.object).not.toHaveProperty("x");
