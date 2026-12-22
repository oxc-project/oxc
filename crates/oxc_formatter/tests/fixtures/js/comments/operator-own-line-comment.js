// DIVERGENCES.md#operator-own-line-comment
// A block comment alone on its line keeps both breaks behind an operator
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
