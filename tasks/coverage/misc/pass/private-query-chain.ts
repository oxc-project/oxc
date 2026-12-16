class C {
  #data = { value: 1 };
  getValue(other: C): typeof other.#data.value {
    return other.#data.value;
  }
}
