interface I {
  readonly get x(): number;
  readonly set x(value: number);
  public get y(): number;
}

type T = {
  readonly get z(): number;
};
