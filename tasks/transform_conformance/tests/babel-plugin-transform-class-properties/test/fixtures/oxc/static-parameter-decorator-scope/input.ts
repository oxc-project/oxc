class Outer {
  static Inner = class {
    method(@dec(() => 1) value) {}
  };
}
