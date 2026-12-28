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
// One comment in the operand's own parens, one behind them
!((() => a /* c */) /* d */);
!((a ? b : c /* c */) /* d */);
!(// c
/* d */ () => a);
