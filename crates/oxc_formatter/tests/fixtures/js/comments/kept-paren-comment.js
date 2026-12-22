// DIVERGENCES.md#paren-comment-fixpoint, DIVERGENCES.md#kept-paren-comment-position
// A block comment inside source parens the output keeps (precedence, a unary's own) stays inside them
x = (a & (b | c /* c */)) !== 1;
Debug.assert((flags2 & (16 /* Optimistic */ | 32 /* FileLevel */)) !== 32 /* FileLevel */, "msg");
x = (a & (b | c) /* c */) !== 1;
x = a & (b | c /* c */);
function isHex(c) {
  return ((0x30/* 0 */ <= c) && (c <= 0x39/* 9 */)) ||
         ((0x41/* A */ <= c) && (c <= 0x46/* F */)) ||
         ((0x61/* a */ <= c) && (c <= 0x66/* f */));
}
x = (a + (b /* c */)).c;
var ws = _ws || (dense ? ([]/*:any*/) : ({}/*:any*/));

// Parens the formatter adds never take a comment in
foo(x || a && b /* c */);
foo(x || (a && b /* c */));

// A line comment rides past the kept `)`: the outermost node ending at that run prints it,
// so the same group breaks on every pass
x = (a & (b | c // c
)) !== 1;
foo((a & (b | c // c
)) !== 1, d);
x = (a && (b || c // c
)) !== 1;
const z = (a && (b || c // c
)) + 1;
x = a || (b ? c : (d // e
));

// A dropped pair holds nothing: the comment moves behind the `;`
function call(o) {
  if (o.length === 0) return (new_buf(0)/*:any*/);
  return ({ next: next, push: push }/*:any*/);
}

// A return's group-fit parens: inside when the argument breaks, behind the `;` when it fits
function groupFit() {
  return (a && b /* c */);
  return (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa && bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb /* c */);
}

// A callee's kept pair too, before its opener
(a ? b : c /* c */)();
x = (a || b /* c */)();
(flag ? yes : (no /* fallback */))();

// Where the parent prints the comments behind the expression
(a?.b /* c */)`t`;
(a || b /* c */)`t`;
if ((a, b /* c */)) {}
if (((a), b /* c */)) {}
if ((a, (b) /* c */)) {}
x = a ? (x = b /* c */) : c;
x = a ? (x = (b) /* c */) : c;
x = (y = (b) /* c */);
x = `${(x = b /* c */)}`;
x = `${(x = (b) /* c */)}`;
x = `${(a, b /* c */)}`;
x = `${(a, (b) /* c */)}`;
x = `${((a), b /* c */)}`;
class A extends (x = b /* c */) {}
class A2 extends (x = (b) /* c */) {}
class A3 extends (!b /* c */) {}
class A4 extends (!(b) /* c */) {}
class A5 extends (a || b /* c */) {}
class A6 extends (a`t` /* c */) {}
(!(b) /* c */).c;
(!b /* c */).c;
(!(b) /* c */)();
(await_ || (b) /* c */).c;
for (k of (a, b /* c */)) {}
foo((x = (b) /* c */));
foo((a, (b) /* c */));
