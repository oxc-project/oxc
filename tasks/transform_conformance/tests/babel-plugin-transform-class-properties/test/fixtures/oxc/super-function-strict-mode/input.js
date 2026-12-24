class A {
  static x = class B extends S {
    y = this;
    constructor(z = super()) {}
  };
}

class C {
  method() {
    return class D extends S {
      y = this;
      constructor(z = super()) {}
    };
  }
}
