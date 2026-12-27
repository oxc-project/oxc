class C {
  #tag() { return this; }

  static test(value) {
    let calls = 0;
    const receiver = () => { calls++; return value; };

    expect((receiver().#tag)`x`).toBe(value);
    expect(((receiver()?.#tag))`x`).toBe(value);
    expect(receiver().#tag`x`).toBe(value);
    expect((receiver()?.#tag)()).toBe(value);
    expect(calls).toBe(4);
  }

  static testNullish(value) {
    let substitutions = 0;
    expect(() => (value?.#tag)`${++substitutions}`).toThrow(TypeError);
    expect(substitutions).toBe(1);
    expect(() => (value.#tag)`${++substitutions}`).toThrow(TypeError);
    expect(substitutions).toBe(1);
  }
}

C.test(new C());
C.testNullish(null);
C.testNullish(undefined);
