// DIVERGENCES.md#operator-own-line-comment
// A block comment alone on its line keeps both breaks behind an operator
x = capture ? 1
/* c */
: 0;
x = capture
/* c */
? 1 : 0;
x = capture ? 1 :
/* c */
0;
x = capture ? 1
// c
: 0;
// The right-hand side's own-line comment breaks after the `=`, not the pattern
const { if: ifValue, then: thenValue, else: elseValue } =
/* c */
schema;
x = ok ? 1 :
/* eslint-disable-next-line no-undef */
missing;
