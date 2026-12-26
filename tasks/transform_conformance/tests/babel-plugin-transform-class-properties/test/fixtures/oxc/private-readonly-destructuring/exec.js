class Item {
  get #value() { return 1; }
  #method() {}

  check() {
    const events = [];
    const target = () => {
      events.push("target");
      return this;
    };
    const source = {
      get data() {
        events.push("get");
      },
    };
    const iterable = {
      *[Symbol.iterator]() {
        try {
          events.push("next");
          yield 1;
        } finally {
          events.push("close");
        }
      },
    };

    expect(() => {
      [target().#value] = iterable;
    }).toThrow(TypeError);
    expect(events).toEqual(["target", "next", "close"]);

    events.length = 0;
    expect(() => {
      ({ data: target().#method = events.push("default") } = source);
    }).toThrow(TypeError);
    expect(events).toEqual(["target", "get", "default"]);

    expect(() => {
      [this.#method] = { *[Symbol.iterator]() { throw new RangeError(); } };
    }).toThrow(RangeError);
  }
}

new Item().check();
