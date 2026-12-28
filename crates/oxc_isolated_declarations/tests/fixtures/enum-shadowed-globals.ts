export const enum Values {
  Infinity = 3,
  NaN = 6,
  Sum = Infinity + NaN,
}

export enum Labels {
  NaN = "missing",
  Alias = NaN,
}

export enum Runtime {
  Infinity = Number(4),
  A = Infinity + 1,
  NaN = Number(3),
  B = NaN,
}
