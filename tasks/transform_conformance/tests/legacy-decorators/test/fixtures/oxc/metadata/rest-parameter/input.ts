class Example {
  constructor(first: string, @dec ...rest: number[]) {}

  run(@dec ...args: string[]) {
    return class {
      @ignored method() {}
    };
  }
}
