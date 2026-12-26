class FieldBeforeAccessor {
  c = d;
  accessor a = this.c;
  e: number;
  static accessor g = h;
}
