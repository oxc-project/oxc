// DIVERGENCES.md#member-property-own-line-comment
class A {
  #b;
  m() {
    x = a
      // comment
      .b;
    x = a
      // comment
      .#b;
    return a
      // comment
      .#b;
  }
  n() {
    return a
      // comment
      .b;
  }
}
// In a member chain with a call too: the commented member starts the tail on its own line
x = a
/*e*/
.b.call(1, 2);
x = a
// e
.b
// e2
.c.d.call(1, 2);
function f() {
  return (
    /*istanbul ignore start*/
    _base
    /*istanbul ignore end*/
    .
    /*istanbul ignore start*/
    default
    /*istanbul ignore end*/
    .prototype.equals.call(jsonDiff, left, right)
  );
}
// DIVERGENCES.md#member-suppression-target
x = a(  1 )
  // prettier-ignore
  .c;
