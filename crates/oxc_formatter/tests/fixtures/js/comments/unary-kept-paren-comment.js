// The parens of its own hold the comment, no second pair
!(() => a // c
);
!(() => a /* c */);
!(a ? b : c /* c */);
!(a, b /* c */);
-(a = b /* c */);
async function f() {
  return -(await (a /* c */));
}
