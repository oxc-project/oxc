class Child extends Parent {
  async method() {
    super.value++;
    --super.value;
    super[key()]++;
    super.value += await step();
    super[key()] **= 2;
    super.value ??= 1;
    super[key()] &&= 1;
  }
}
