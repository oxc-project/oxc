let _super;
class A {}
babelHelpers.defineProperty(A, "x", (_super = function () {
  "use strict";

  babelHelpers.defineProperty(this, "y", this);
  return this;
}, class B extends S {
  constructor(z = _super.call(super())) {}
}));

class C {
  method() {
    let _super2;
    return _super2 = function () {
      babelHelpers.defineProperty(this, "y", this);
      return this;
    }, class D extends S {
      constructor(z = _super2.call(super())) {}
    };
  }
}
