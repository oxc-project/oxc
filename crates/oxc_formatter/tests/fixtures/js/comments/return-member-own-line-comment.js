// DIVERGENCES.md#return-member-comment-no-parens
function* f() {
  return a
    // c
    .b;
  return a()
    // c
    .b()
    .c();
  return a() // c
    // d
    .b();
  throw a.b
    // c
    ?.c;
  yield a
    // c
    .b();
  // Not one before the argument
  return (
    // c
    a
      // d
      .b
  );
  // The argument's own reasons
  return a
    // c
    .b || c;
  return a
    // c
    .b, c;
}
