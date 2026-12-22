const x = 42;
class C {
  field = x;
  constructor(x, first, second) {
    ({ x } = first);
    ({ x = x + 1 } = second);
    this.value = x;
    {
      let x;
      ({ x = 1 } = second);
      this.shadow = x;
    }
  }
}
