// DIVERGENCES.md#conditional-operator-own-line-comment
x = a
  // why b
  ? b
  // why d
  : d;
x = capture ? 1
/* c */
: 0;
x = ok ? 1
/* eslint-disable-next-line no-undef */
: missing;
x = a
  ? b
  // one
  : c
  // two
  ? d
  // three
  : e;
const matrix = isIdentity
  ? identity
  // prettier-ignore
  : [1, 0,
     0, 1];

// Behind the operator in the source
x = a ? b :
// c
d;
x = a ? b : // c
d;
