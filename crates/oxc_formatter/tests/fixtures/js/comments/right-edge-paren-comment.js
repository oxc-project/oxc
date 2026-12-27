// A line comment in the dropped parens at the right edge prints after the
// whole expression on the first pass, without breaking the groups on the edge
// (DIVERGENCES.md#paren-comment-fixpoint)
sum = a + (
  b // binary
);
both = a && (
  b // logical
);
nested = a + (b + (
  c // kept precedence parens
));
foo(a + (
  b // call argument
), 1);
foo(() => (
  x // arrow body
), 1);
curried = (a) => (b) => (
  x // arrow chain
);
function f() {
  return a + (
    b // return argument
  );
}
block = a + (b /* block comment */);

// Stays inside the parens kept around it
cast = a + /** @type {T} */ (
  b // JSDoc cast
);
negated = !(
  c // unary argument
);
ignored = a && (b ?? c // prettier-ignore
);
verbatim = /* prettier-ignore */ a + (b /* suppressed */);
// Inside kept source parens: the operand's precedence pair, the unary's own, the return's
function g() {
  return !!(flags & (4 | 8 /* parens of its own */));
}
function h() {
  return (
    a ||
    (b && c) // after the argument
  );
}
// The operand of a prefix update drops its parens
x = ++(a // operand
);
x = --(a /* operand */);
// Inside parens dropped in a kept pair, it rides past that pair
x = (a & (b // dropped
)) !== 1;
x = [++(a /* operand */), b];
