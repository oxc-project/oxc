// DIVERGENCES.md#default-value-comment
function f(a = (
  /** @type {T} */
  (g())), b = (
  /* @__PURE__ */
  g()), c = (
  // prettier-ignore
  d   +e), h = // prettier-ignore
  i   +j, k = /** @type {T} */
  (l)) {}
({ a = (
  // prettier-ignore
  b   +c) } = x);
[a = (
  // prettier-ignore
  b   +c)] = x;
// Any other comment too
function f(a = (
  // c
  b), d = // e
  g) {}
[a = (
  // c
  b)] = x;
[a /* c */ =
// d
b] = x;
[a = // c
f(x) // d
] = x;
[a = // c
foo // d
.bar()] = x;
(a = // c
() => { b }) => {};
// A suppression inside the dropped parens of the value
({ a = (// prettier-ignore
source  (  )).items } = b);
