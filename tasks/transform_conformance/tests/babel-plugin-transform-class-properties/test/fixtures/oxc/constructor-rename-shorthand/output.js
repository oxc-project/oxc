const x = 42;
class C {
  constructor(_x, first, second) {
    babelHelpers.defineProperty(this, "field", x);
    ({ x: _x } = first);
    ({ x: _x = _x + 1 } = second);
    this.value = _x;
    {
      let x;
      ({ x = 1 } = second);
      this.shadow = x;
    }
  }
}
