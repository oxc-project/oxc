class C {
  #prop?: number = 1;
  static #staticProp: number | string = 1;

  method() {
    this.#prop!++;
    --(this.#prop as number);
    (<number>C.#staticProp)--;
    return ++(C.#staticProp satisfies number)!;
  }
}
