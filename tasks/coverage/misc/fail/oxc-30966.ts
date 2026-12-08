class A {
  readonly get x() { return 1; }
  readonly set x(value: number) { }
}

interface I {
  readonly get y(): number;
  readonly set y(value: number);
}
