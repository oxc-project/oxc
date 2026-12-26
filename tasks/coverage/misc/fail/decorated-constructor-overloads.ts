class A {
  @dec constructor();
  constructor() {}
}

class B {
  constructor();
  @dec constructor() {}
}

class C {
  constructor(@dec x: number);
  constructor(@dec x: number) {}
  method(@dec ...args: number[]): void;
  method(@dec ...args: number[]) {}
}
