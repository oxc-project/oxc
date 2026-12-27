using resource = null;

class C {
  [C.instance] = C;
  [(() => C)()] = 1;
  static [C] = C;
  static [f(() => C)] = 1;
  [C.method]() {
    return C;
  }
}

let D;
const x = class D {
  [D.instance] = D;
  static [D] = D;
  static [f(() => D)] = 1;
  [D.method]() {}
};

export { C, D, x };
