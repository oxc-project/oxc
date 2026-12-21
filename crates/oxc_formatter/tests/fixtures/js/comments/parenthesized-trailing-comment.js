// A trailing comment right before the closing source paren stays inside the
// parentheses when they survive in the output (Prettier >= 3.9):
// sequence/assignment as a declarator init, return argument, arrow expression
// body, or an assignment's right-hand side
const x1 = (a, b, c /* comment */);
const x2 = (a = c /* comment */);
assigned = (a, b, c /* comment */);
nested = other = (a, b /* nested right */);
fn = () => (a, b, c /* abc */);
fn2 = () => (a = b /* abc */);
const g = () => (a, b /* arrow in init */);
function f() {
  return (a, b, c /* ret seq */);
  return (a = c /* ret assign */);
}
multilineCase = (someParameter) => (
  someVeryLongExpressionName,
  anotherVeryLongExpressionName,
  yetAnotherVeryLongExpressionName /* abc */
);

// Wherever the parens are kept, the comment stays inside them, unlike Prettier
// (DIVERGENCES.md#kept-paren-comment-position); removable parens are dropped,
// so the comment moves behind the semicolon
(a, b, c /* stmt */);
(foo() /* removable */);
callee((a, b /* call arg */));

// throw and `export default` too (Prettier keeps it between `)` and `;`, or
// prints `(a, b) /* c */;`)
function t() {
  throw (a = b /* throw assign */);
}
export default (a, b /* export default */);
