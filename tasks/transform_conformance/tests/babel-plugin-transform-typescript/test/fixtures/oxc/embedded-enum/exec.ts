function read(x: boolean) {
  if (x) const enum E { A = 1 }
  const enum E { B = 2 }
  return E.B;
}
expect(read(false)).toBe(2);
