// DIVERGENCES.md#line-comments-apart
x = (b // inner
); // outer
x = (b // inner
); /* outer */
const y = b // inner
; // outer
export default (b // inner
); // outer
function f() {
  return (b // inner
  ); // outer
}
class A { p = (b // inner
); // outer
}
o = { a: (b // inner
) // outer
, c };
a // one
.b // two
.c; // three
x // one
= // two
b;
import a from "a" // one
; // two
for (x of /* a */ // b
y); // c
x = (b // inner
); /* outer */ /* more */
function g() {
  return (b // a
  ); /* b */ /* c */
}
a // one
.b // two
.c();
import a // one
from // two
"b";
import * as a // one
from /* two */ "b";
for (a // one
of // two
b);
for (a // one
in /* two */ b);
// DIVERGENCES.md#member-line-comment-indent
x = `long ${a // c
.b} long`;
