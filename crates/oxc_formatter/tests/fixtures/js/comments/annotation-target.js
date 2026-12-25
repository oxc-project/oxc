// The parens limit the annotation to the call inside them: without them it is for the whole chain
(/* @__PURE__ */ f()).g();
(/* @__PURE__ */ f())();
(/* @__PURE__ */ f())`a`;
(/* @__PURE__ */ f().a).g();
(/* @__PURE__ */ f()?.a)?.g();
(/* @__PURE__ */ new F())[0]();
(/* @__PURE__ */ a).g();
a = (/* @__PURE__ */
f(1).b(2)).c().d((x) => x).e();
b = (/* @__PURE__ */ require("aaaaaaaaaaaaaaaaaaaaaaaaaaaa")).bbbbbbbbbbbbbbbb((x) => x).ccccccccccccccc();

// Not needed
(/* @__PURE__ */ f()).a;
a = (/* @__PURE__ */ f());
(/* c */ f()).g();

for (const a of (
  /* @__PURE__ */
  f()
)) {
}

// For the function behind it
f(a, /* @__NO_SIDE_EFFECTS__ */
() => {});
a = b ? /* @__NO_SIDE_EFFECTS__ */
() => {} : c;
a = (/* @__NO_SIDE_EFFECTS__ */ function () {}, b);

// A `return` starts it on its line, with the parens it keeps or the ones added to what it is for
function g() {
  return (
/* c */ /* @__PURE__ */
a() || b).c;
  return (
/* c */ /* @__PURE__ */
a() % b * c) + d;
  return (
/* @__PURE__ */
a() % b * c) + d;
  return (
/* @__PURE__ */
a() * b) + c;
}

// Inside the parens added to what it is for, wherever the whole starts
/* @__PURE__ */ a() && b || c;
x = /* @__PURE__ */ a() % b * c;
x = d + /* @__PURE__ */ a() * b % c * d;
x = (/* @__PURE__ */ a() && b || c).d;
f(a, /* c */
/* @__PURE__ */
a() % b * c);
for (const a of
/* @__PURE__ */
b() % c * d) {}
x = /** @type {A} */ a && b || c;

// As a block with a line comment behind it
x = /* @__PURE__ */ // c
a() && b || c;
f(a, b || /* @__PURE__ */ // c
a() * b % c);
x = a ? /* @__PURE__ */ // c
b() ?? c : d;
x = // @__PURE__
a() && b || c;
x = /* @__PURE__ */ // c
a() * b % c * d;
x = <a>{/* @__PURE__ */ // c
a() && b || c}</a>;

// In dropped parens or in kept ones too
x = (/* @__PURE__ */ // c
a()) && b || c;
x = (
/* @__PURE__ */
a()) && b || c;
x = (/* @__PURE__ */ // c
a() && b || c).d;
x = (/* @__PURE__ */ (// c
a()) || b).c;
x = [...
/* @__PURE__ */
a() && b || c];

// The parens of a sequence
/* @__PURE__ */ a(), b;

// A plain comment before it keeps its side
x = y || /* c */ /* @__PURE__ */ a() && b;

// For the call around the function, so outside the parens of that one
function g() {
  return (/* @__PURE__ */ // c
  function () {}());
}

// With a comment on a line of its own behind it, or around a pair the source has
x = /* @__PURE__ */
/* eslint-disable-next-line */
a() && b || c;
x = (// c
/* @__PURE__ */ a() || b).c && d || e;
x = { [
/* @__PURE__ */
a() && b || c]: 1 };
for (const a of /* c */
/* @__PURE__ */
b() % c * d) {}
// An arrow's body
x = () => (
/* @__PURE__ */
a(), b);
x = () => (// c
/* @__PURE__ */ a(), b);
x = () => ((/* @__PURE__ */ // c
a()), b);
