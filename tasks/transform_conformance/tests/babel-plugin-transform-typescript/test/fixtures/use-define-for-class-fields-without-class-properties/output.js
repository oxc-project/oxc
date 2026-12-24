var _e;
let _y, _y2, _a, _c, _y3, _a2, _c2;

class Cls {
  y = 1;
  @dce z;
  #x;
  #y = 1;
  @dce #z;
  [x];
  [y] = 1;
  @dce [z];
}

class ClsWithConstructor extends Cls {
  constructor() {
    console.log("before super()");
    super();
    console.log("after super()");
  }
  y = 1;
  @dce z;
  [x];
  [y] = 1;
  @dce [z];
}

class StaticCls {
  static {
    this.y = 1;
  }
  @dce static z;
  static {
    this[_y] = 1;
  }
  @dce static [(x, _y = y, z)];
}

class ClsWithComputedKeyMethods {
  constructor() {
    this[_y2] = 1;
    this[_a] = 2;
    this[_c] = 3;
    this.#_0_accessor_storage = 4;
  }
  [x()]() {}
  [(_y2 = y(), z())]() {}
  #_0_accessor_storage;
  get [(_a = a(), b(), _c = c(), _e = e())]() {
    return this.#_0_accessor_storage;
  }
  set [_e](value) {
    this.#_0_accessor_storage = value;
  }
}

class StaticClsWithComputedKeyMethods {
  static [x()]() {}
  static {
    this[_y3] = 1;
  }
  static [(_y3 = y(), z())]() {}
  static {
    this[_a2] = 2;
  }
  static {
    this[_c2] = 3;
  }
  static accessor [(_a2 = a(), b(), _c2 = c(), e())] = 4;
}
