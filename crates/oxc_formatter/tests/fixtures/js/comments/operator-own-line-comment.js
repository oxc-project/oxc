// DIVERGENCES.md#operator-own-line-comment
// A block comment alone on its line keeps its break behind an operator, both behind a keyword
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
