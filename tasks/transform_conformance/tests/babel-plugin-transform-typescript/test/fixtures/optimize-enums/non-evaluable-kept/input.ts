enum Runtime {
  X = Math.random(),
  Y,
  One = 1,
  Z = Runtime.X + Runtime.One,
  Nested = ((Runtime: number) => Runtime)(Runtime.Y),
}

Runtime.X;
