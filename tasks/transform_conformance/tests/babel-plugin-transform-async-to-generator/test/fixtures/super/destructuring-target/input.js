class Child extends Parent {
  async method() {
    [super.value, super[key()]] = source;
    ({ value: super.value = 1, ...super.rest } = source);
    for (super.value of source);
    for (super[key()] in source);
  }
}
