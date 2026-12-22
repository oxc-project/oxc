class C {
  #o = { x: 1, y: 2 };

  test(base) {
    return [delete (base?.#o.x), delete (base?.#o?.y)];
  }

  get object() {
    return this.#o;
  }
}

const c = new C();
expect(c.test(null)).toEqual([true, true]);
expect(c.object).toEqual({ x: 1, y: 2 });
expect(c.test(c)).toEqual([true, true]);
expect(c.object).not.toHaveProperty("x");
expect(c.object).not.toHaveProperty("y");
