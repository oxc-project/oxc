class Base {
  tag(strings, value) {
    return [this, strings.raw, value];
  }

  static tag(strings, value) {
    return [this, strings.raw, value];
  }
}

let calls = 0;
function key() {
  calls++;
  return "tag";
}

class Derived extends Base {
  static saved = super[key()]`a${1}b`;

  #instanceTag() {
    return super.tag`c${2}d`;
  }

  static #staticTag() {
    return super[key()]`e${3}f`;
  }

  static test(instance) {
    expect(instance.#instanceTag()).toEqual([instance, ["c", "d"], 2]);
    expect(this.#staticTag()).toEqual([this, ["e", "f"], 3]);
  }
}

expect(Derived.saved).toEqual([Derived, ["a", "b"], 1]);
Derived.test(new Derived());
expect(calls).toBe(2);
