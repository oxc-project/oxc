class FieldBeforeAccessor {
  c = d;
  accessor a = this.c;
  e = f;
  static accessor g = h;
  static i = this.g;
}

class ComputedKeys {
  [a()] = 1;
  accessor [b()] = 2;
  [c()] = 3;
}

class AccessorOnly {
  accessor a = b;
}

class DecoratedAccessor {
  c = d;
  @dec accessor a = this.c;
  e = this.a;
}
