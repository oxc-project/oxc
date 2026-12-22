import { Outer, unused } from "mod";

function branches(x: number) {
  if (x) const enum E { A = 1 }
  else const enum F { B = external(x, unused) }
  if (x) const enum G { C } else const enum G { D = 1 }
}

function loops(xs: number[]) {
  while (xs.length) const enum A { X }
  do const enum B { X } while (xs.length);
  for (;;) const enum C { X }
  for (const i in xs) const enum D { X = i }
  for (const x of xs) const enum E { X = x }
}

function merged(x: number) {
  const enum Before { A = 1 }
  if (x) const enum Before { B = 2 }
  if (x) const enum After { A = 1 }
  const enum After { B = 2 }
  return [Before.A, After.B];
}

function references(x: number) {
  if (x) const enum Outer { A = 2 }
  if (x) const enum Missing { A = 3 }
  return [Outer, Missing];
}
