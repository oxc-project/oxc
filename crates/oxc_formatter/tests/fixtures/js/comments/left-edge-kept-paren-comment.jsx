// DIVERGENCES.md#kept-paren-comment-position, DIVERGENCES.md#left-edge-paren-comment
// A same-line block comment stays inside the parens the output keeps, at their start as at their end
// (outside for a sequence as an arrow's body)
x = typeof (/* c */ a || b).c;
x = !(/* c */ a || b);
x = !(/* c */ a).b;
x = !((/* c */ a || b) && c);
x = !((/* c */ a) || b);
x = -(/* c */ a, b).c;
x = !(/** @type {T} */ (a)).b;
x = !(/* @__PURE__ */ a() || b).c;
f = () => (/* c */ a, b);
f = () => ((/* c */ a), b);
f = () => (/* c */ a || b).c;
f = (a) => (b) => (/* c */ a, b);
el = <A {...(/* c */ a || b).c} {...(/* c */ a).c} {.../* c */ (a || b).c} />;
(/* c */ function () {})();
(/* c */ { a: 1 }).b;
(/* c */ async () => { a })();
y = w && (/* c */ a ? b : c);
y = w ? (/* c */ a, b) : (/* d */ c ? d : e);
foo((/* c */ a, b));
foo(/* c */ a || b && c);
foo(/* c */ (a || b).c);
y = (/* c */ (a || b) && c) || d;
y = ((/* c */ a) || b) && c;
y = (
  /* c */
  a || b) && c;
y = (// c
  a || b) && c;
y = (/* c */ // d
  a || b) && c;
y = ((/* c */ a || b)) && c;
y = `${(/* c */ a, b)}`;
return_: { (/* c */ a || b)(); }
new (/* c */ a())();
new (/* c */ a().b)();
class A extends (/* c */ a, b) {}
y = (/* c */ yield_ => a)(1);
function g() { return (/* c */ a, b); }
function h() { return (/* c */ a || b); }
function* k() { (/* c */ yield a).b; }
async function l() { (/* c */ await a)(); (/* c */ await a) ** b; }
for ((/* c */ a || b).c of d) {}
