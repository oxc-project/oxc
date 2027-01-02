"use strict"; // directive
export type A = number; /** @deprecated */
export type B = string;
function f() {} /* first */ /** @deprecated */
function g() {}
class C {
  a: number; /** @deprecated */
  b: string;
}
if (x) foo(); // trailing
if (x) {} else if (y) bar(); // alternate
while (x) if (y) break; // nested
switch (x) {
  case 1:
    a();
    b(); // fall through
  default: c(); // last
}
