// DIVERGENCES.md#left-edge-paren-comment
// A comment in the dropped parens at an expression's left edge leads the outermost node starting there
x = (/* c */ a ? b : c) && d || e;
x = (
  // c
  a ? b : c) && d || e;
x = (
  // c
  a || b).c;
x = foo((/* c */ a || b).c + 1, d);
function f() {
  return (
    // c
    a ? b : c
  ) && d || e;
}
x = `${(
  // c
  a || b).c}`;
x = [...(
  /* c */
  a || b).c];
x = !(/* c */ a).b;
x = !(
  // c
  a || b).c;
x = +(/* @__PURE__ */ /re/.exec(ua) || [0, 0])[1];

// One binding to what follows it (a pure annotation, a cast, a suppression) stays inside the parens
x = ((/* @__PURE__ */ a() || b))();
x = ((/* @__PURE__ */ a - b) / c) * 100;
x = (/* @__PURE__ */ isObject(item) ? keys?.length ? keys.map((k) => item[k]) : Object.values(item) : [item]).map((v) => String(v).toLowerCase());
x = ((/* prettier-ignore */ a   +b) && c) || d;
x = [
  // prettier-ignore
  (/* c */ a)   +   b,
];
x = (/** @type {A} */ (/** @type {B} */ (y)).length || z);
function g() {
  return (/** @type {T} */
    function h() {
      return 1;
    }(1, 2));
}

// The layouts decided before the expression prints see it too
function i(a = (/* c */ b || c).d, { e = (// c
  b || c).d } = {}, g = (
  // c
  b || c).d) {}
class A extends (/* c */ a || b).c {}
class B extends (// c
  a || b)() {}
class C extends (
  /* c */
  a || b)() {}
x = <A {...(/* c */ a || b).c} d={(/* c */ a || b).c()}>{(/* c */ a || b).c(() => { d; })}</A>;
x = <A {...(/* @__PURE__ */ a()).b} {.../** @type {T} */ (c)} />;
x = (
  // prettier-ignore
  a   +   b).c;
x = (/* @__PURE__ */ /* c */ a() || b)();
x = (/* c */ /* @__PURE__ */ a() || b)();

// A suppressed node on the way prints verbatim, with the comment
x = (/* c */ a).b // prettier-ignore
  ? c : d;

x = (
  // c
  require)("a");
require((// c
  a).b, other);
for (a in (
  // c
  b || c).d) {}
// One binding to the start of the argument joins it in the added parens
function g() {
  return (/* @__PURE__ */
    a() || b).c;
  return (/* @__PURE__ */ /* c */
    a() ? b : c)`x`;
  return (/* @__PURE__ */
    a()).c;
}
// Not one in front of another `(`: a break right behind the keyword would end the statement
function h() {
  return (/** @type {T} */
  (a || b)).c;
  throw (/* @__PURE__ */
  (a() || b)).c;
}
// A pure annotation is for the call, not for the function in parens of its own
new (/* @__PURE__ */ function () { a }())();
new (/* @__PURE__ */ class { }.b())();
new (/* @__PURE__ */ a())();
(/* @__PURE__ */ function () { a }() || b).c;
