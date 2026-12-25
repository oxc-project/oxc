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
x = a ?
// c
b : d;
x = a ?
/* c */
b : d;
x = a
  ? /* c */
    b
  : d;
x = a ? /* c */
b : d;
x = a // on the test's line
// c
? b : d;
x = a ?
/* @__PURE__ */
b() : d;
x = a ? (
/* @__PURE__ */
b() || c).d : e;
x = a
/* prettier-ignore */
? b  +  c : d;

// One that would bind to the branch from behind the operator stays before it
x = flag
/* @__PURE__ */
? effect() : other();
x = a
? b
/** @type {T} */
: (c, d);
// Behind it, it joins what it binds to. In the parens added to the branch it keeps its line
x = a ?
/* @__PURE__ */
b() ?? c : d;
x = a ? (
/* @__PURE__ */
b()) : c;
x = a ?
/* @__PURE__ */
/* eslint-disable-next-line */
b() : c;

// Behind the parens the test or the branch keeps
x = (// c
a, b) // d
? c : d;
x = a ? (// c
b, c) // d
: d;
// Behind a `)` that starts its line, dropped or not
x = (a
) /* c */ ? (b
) /* d */ : d;
// A blank line behind it is kept
x = a ?
// c

b : d;
