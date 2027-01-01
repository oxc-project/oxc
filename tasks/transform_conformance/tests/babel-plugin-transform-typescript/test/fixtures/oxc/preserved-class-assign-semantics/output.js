let _k, _n;
// Static auto-accessors are kept, other fields use assignment semantics.
class StaticAccessor {
  static accessor a = b;
  static {
    this.c = d;
  }
}
// Instance auto-accessors are lowered when a field initializer moves into the constructor.
class InstanceAccessor {
  constructor() {
    this.#_a_accessor_storage = b;
    this.c = d;
  }
  #_a_accessor_storage;
  get a() {
    return this.#_a_accessor_storage;
  }
  set a(value) {
    this.#_a_accessor_storage = value;
  }
  c;
  static {
    this.e = f;
  }
}
class FieldBeforeAccessor {
  constructor() {
    this.c = d;
    this.#_a_accessor_storage = this.c;
    this.e = f;
  }
  c;
  #_a_accessor_storage;
  get a() {
    return this.#_a_accessor_storage;
  }
  set a(value) {
    this.#_a_accessor_storage = value;
  }
  e;
  static accessor g = h;
}
// No field initializer moves, so the auto-accessor is kept.
class AccessorWithoutMovedField {
  #a = b;
  accessor c = this.#a;
  d;
  static {
    this.e = f;
  }
  constructor(p) {
    this.p = p;
  }
}
// Fields before a kept initializer stay, so initializers keep their order.
class FieldBeforeDecoratedAccessor {
  constructor() {
    this.e = f;
    this.#_g_accessor_storage = this.e;
  }
  a = b;
  accessor c = this.a;
  @dec accessor d = this.c;
  e;
  #_g_accessor_storage;
  get g() {
    return this.#_g_accessor_storage;
  }
  set g(value) {
    this.#_g_accessor_storage = value;
  }
}
// Class decorators are kept, fields use assignment semantics.
@dec class DecoratedClass {
  a;
  static {
    this.c = d;
  }
  constructor(p) {
    this.p = p;
    this.a = b;
  }
}
// Decorated fields are kept for the downstream decorator transform.
class DecoratedFields {
  constructor() {
    this.e = f;
  }
  a = b;
  @dec c = d;
  e;
  static {
    this.g = h;
  }
  @dec static i = j;
}
// Pending computed keys move past a kept field with a non-computed key.
class KeptLiteralKey {
  static {
    this[_k] = 1;
  }
  @dec "x" = 2;
  @dec [(_k = k(), m())] = 3;
}
// A `declare` field is erased, so pending computed keys skip it.
class KeptDeclareKey {
  static {
    _n = n();
  }
  static {
    this[_n] = 1;
  }
  accessor p = 1;
}

