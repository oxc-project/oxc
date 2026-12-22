// DIVERGENCES.md#default-value-binding-comment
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
// Any other one leads or trails the whole
function f(a = (
  // c
  b), d = // e
  g) {}
[a = (
  // c
  b)] = x;
