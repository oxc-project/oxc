// Places where the general rules were not applied
a()
  .b./* c */ c()
  .d();
a().b.
// c
c.d().e();
x = a?.b?.(c)?./* c */ [d];
function f // c
(a) {}
function f /* c */ (a) {}
x = async function // c
(a) {};
x = function* // c
() {};
class A { f // c
(a) {} [g] // c
() {} }
x = { f // c
(a) {} };
export * as a
// c
from "a";
export * as b from
// c
"b";
export * as c // c
from "c";
class B extends C
/* c */
{ a }
const { a, b: c } // c
= d;
const { a, b: { c } } // c
= d;
({ a, b: c } // c
= d);
function* g() {
  yield (a /* c */);
  yield (a && b /* c */);
  yield (a, b /* c */);
  x = (yield (a /* c */)).b;
  yield (
    // c
    a /* d */);
}
a().b.// c
x();
function* h() {
  x = // c
  yield (a /* d */);
}
function f({ a } // c
= b) {}
for (const a of // c
b.c) {}
x = { [a /* c */] /* d */ () {}, [a // c
] () {} };
