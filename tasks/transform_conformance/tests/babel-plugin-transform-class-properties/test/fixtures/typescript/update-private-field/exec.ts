class C {
  #prop?: number = 1;
  static #staticProp: number | string = 1;
  value = 1;
  get #accessor(): number | undefined {
    return this.value;
  }
  set #accessor(value) {
    this.value = value!;
  }

  prop() {
    return [this.#prop!++, ++this.#prop!, (this.#prop as number)--, --(<number>this.#prop), this.#prop];
  }
  static prop() {
    return [(C.#staticProp as number)++, ++(C.#staticProp satisfies unknown as number), C.#staticProp];
  }
  accessor() {
    return [this.#accessor!++, --(this.#accessor as number), this.value];
  }
}

expect(new C().prop()).toEqual([1, 3, 3, 1, 1]);
expect(C.prop()).toEqual([1, 3, 3]);
expect(new C().accessor()).toEqual([1, 1, 1]);
