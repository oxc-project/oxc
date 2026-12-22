// DIVERGENCES.md#operator-own-line-comment
// An own-line block comment printed behind an operator has lost the break before it,
// so the one after it stays only when the content breaks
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
