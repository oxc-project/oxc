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
}
new (/* @__PURE__ */ a())();
