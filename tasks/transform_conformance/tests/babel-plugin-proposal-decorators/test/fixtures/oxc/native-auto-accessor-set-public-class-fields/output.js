var _a_dec;
let _babelHelpers$toPrope, _a, _c, _init;
class FieldBeforeAccessor {
  constructor() {
    this.c = d;
    this.#_a_accessor_storage = this.c;
    this.e = f;
  }
  #_a_accessor_storage;
  get a() {
    return this.#_a_accessor_storage;
  }
  set a(value) {
    this.#_a_accessor_storage = value;
  }
  static #_g_accessor_storage = h;
  static get g() {
    return FieldBeforeAccessor.#_g_accessor_storage;
  }
  static set g(value) {
    FieldBeforeAccessor.#_g_accessor_storage = value;
  }
  static {
    this.i = this.g;
  }
}
class ComputedKeys {
  constructor() {
    this[_a] = 1;
    this.#_0_accessor_storage = 2;
    this[_c] = 3;
  }
  static {
    _c = c();
  }
  #_0_accessor_storage;
  get [(_a = a(), _babelHelpers$toPrope = babelHelpers.toPropertyKey(b()))]() {
    return this.#_0_accessor_storage;
  }
  set [_babelHelpers$toPrope](value) {
    this.#_0_accessor_storage = value;
  }
}
class AccessorOnly {
  #_a_accessor_storage = b;
  get a() {
    return this.#_a_accessor_storage;
  }
  set a(value) {
    this.#_a_accessor_storage = value;
  }
}
let _a_accessor_storage = /* @__PURE__ */ new WeakMap();
_a_dec = [[void 0, dec]];
class DecoratedAccessor {
  constructor() {
    this.c = d;
    babelHelpers.classPrivateFieldInitSpec(this, _a_accessor_storage, babelHelpers.runInitializers(_init, 8, this, this.c));
    babelHelpers.runInitializers(_init, 11, this);
    this.e = this.a;
  }
  get a() {
    return babelHelpers.classPrivateFieldGet2(_a_accessor_storage, this);
  }
  set a(value) {
    babelHelpers.classPrivateFieldSet2(_a_accessor_storage, this, value);
  }
}
_init = babelHelpers.decoratorStart(null);
babelHelpers.decorateElement(_init, 4, "a", _a_dec, DecoratedAccessor);
babelHelpers.decoratorMetadata(_init, DecoratedAccessor);
