function inline(x: boolean) {
  if (x) const enum E { A = 1 }
  return E.A;
}
