// DIVERGENCES.md#kept-paren-comment-position
// A line or an own-line comment inside kept source parens stays inside, in a block, at both edges
x = b && (c || d // c
);
x = (a || b // c
) && d;
x = (// c
a || b)();
x = (// c1
/* c2 */ a || b /* c3 */ // c4
).d;
x = (a || b
// c
).d;
x = (
// a
b ||
// c
d) && e;
x = z && (1 + // start
1 + // count
1 // length
) * 5;
x = (a ? b : c // c
).d;
x = (-a // c
) ** 2;
x = (a = b // c
) || d;
x = a ? (b, c // c
) : (// d
e, f);
x = `${(a, b // c
)}`;
if ((a, b // c
)) {}
(flag ? yes : (no
// alternate
)
// fallback
)();
async () => {
  x = (await a // c
  ).d;
};

// A sequence is indented in it, a pure annotation keeps its target
x = (
/* @__PURE__ */
f(), g());

// Not claimed by the left operand: a JSDoc comment types the function from inside only
x = b || (/** @param {T} a */
(a) => a);
x = b || (// c
(a) => a /* d */);

// A dropped pair holds nothing
x = (// c
a).b;

// A comment in one leads what the kept pair around it holds
x = ((// c
a) || b).c;
x = ((// c
a), b);
x = (((// c
a || b).c || d).e || f).g;
x = ((
/* c */ /* @__PURE__ */
a) || b).c;

// Not the parens around an arrow's object body
x = y.map((z) => ({ z } // c
));

// A `return` adds no second pair around it
function f() {
  return (// c
  (a) => a)();
  return (// c
  a || b).c;
  return (a || b
  // c
  ).d;
  return ( // out
  (// c
  (a) => a)());
  return (// c
  a)();
  throw (// c
  a || b)();
}
function* g() {
  yield (// c
  a || b)();
}

// In a cast's parens the function keeps its own
x = /** @type {T} */ ((
  /** @param {A} a */
  (a = {}) => a
)());

// With a binding comment too: a `return` or a `throw` may not end its line before the argument
function f() {
  return (// c
  // prettier-ignore
  a  = b);
  return (// c
  /* prettier-ignore */ a  = b);
  return (/* a
  b */ /* @__PURE__ */ g()).h();
  throw (/* a
  b */ a  = b // prettier-ignore
  );
}
(/* @__PURE__ */
// c
a() || b).c;

// Not the line of the element before
f(a, (// c
b, c));
x = [a, (// c
b, c)];

// Behind a line comment in dropped parens it goes with that one (AGENTS.md "Known issues")
(a + (b // c
) /* d */).e;

// A class with decorators is indented once
(
/* c */
@dec
/* d */
@dec
class {
  a = 1;
}
);
// A comment before a cast stays in the pair too
x = (/* c */ /** @type {T} */ (a) || b).c;

// A block comment ending the line of the `(` needs no block, a line comment behind it does
x = (/** @param {A} a */
function (a) {})();
x = (/** @param {A} a */
// c
function (a) {})();
(/* c */ (a) => (b) => c)();

// One binding to what starts the content stays with it
x = (
// c
/* @__PURE__ */ a() || b).c;
x = (
// c
(/* @__PURE__ */ a()) || b).c;

// Before a tag's or a member's object, in the pair around the whole
x = (// c
`a`.b || a`b`).c;

// A trailing suppression keeps the pair, and stays in it
x = (a  ||  b // prettier-ignore
).c;
x = (/* c */ a  ||  b // prettier-ignore
).c;
function f() {
  return (a  +  b // prettier-ignore
  );
}
// A line and a block comment in dropped parens
x = ((
// c
/* d */ a) || b).c;
// Several on a line of their own
x = (
/* a */ /** @param {A} b */
function (b) {})();
x = (
/* a */ /* b */
c || d).e;
// A suppression in it too
x = (
// prettier-ignore
a  .b) && c || d;
f(a || // prettier-ignore
b  &&  c /* d */);
function f() {
  return (// prettier-ignore
  function g(x){return x}(a)).b;
}
