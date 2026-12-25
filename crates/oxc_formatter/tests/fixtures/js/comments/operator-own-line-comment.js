// DIVERGENCES.md#operator-own-line-comment
// A comment alone on its line keeps both breaks behind an operator or a keyword
x = capture ? 1 :
/* c */
0;
x = ok ? 1 :
/* eslint-disable-next-line no-undef */
missing;
x = [...
/* c */
a];
// The right-hand side's own-line comment breaks after the `=`, not the pattern
const { if: ifValue, then: thenValue, else: elseValue } =
/* c */
schema;
// A line of several too
x =
/* a */ /* b */
c;
x = {
/* a */ /* b */
c: 1 };
f(
/* a */ /* b */
c);
// Line comments too
import {} from
// c
"d";
class
// c
A extends
// @ts-expect-error
B {}
async () => { await
// c
a; };
if (a) {} else
// c
if (b) {}
new
// c
A();
