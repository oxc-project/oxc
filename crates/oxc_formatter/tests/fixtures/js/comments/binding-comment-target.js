// A cast, a suppression or a pure annotation ending its line stays before its target

// Behind a conditional's operator
a ? /** @type {T} */
(b) : d;
a ? (/** @type {T} */
(b), c) : d;
a ? b : /** @type {T} */
(c);
a ? /** @type {T} */ (// c
b) : d;
a ? /* @__PURE__ */
b() : d;
a ? // prettier-ignore
b  .  c : d;
a ? b  .  c : // prettier-ignore
d  .  e;
a ? // c
b : d;

// Behind a `,` or an operator
f(a, /* @__PURE__ */
b());
f(a, /** @type {T} */
(() => {}));
f(a, /** @type {T} */
(function () {}));
f(a, /** @type {T} */ (// c
(x) => {}));
f(a, /* @__PURE__ */
(b()));
f(a, /* @__PURE__ */ /* c */
() => {});
f(a /* @__PURE__ */, /* prettier-ignore */ b());
x = [a, /* @__PURE__ */
b(), c];
a || /* @__PURE__ */
b();

// A suppression inside the cast's parens
/** @type {T} */ (/* prettier-ignore */ a  .  b)++;
/** @type {T} */ (/* prettier-ignore */ a  .  b).c;
/** @type {T} */ (/* prettier-ignore */ a  .  b)();
/** @type {T} */ (/* prettier-ignore */ a  .  b) = 1;
/** @type {T} */ (/* prettier-ignore */ a  .  b) + 1;

// A cast default value and a cast superclass, with a comment inside the parens
function f(a = /** @type {T} */ (// c
b)) {}
const { a = /** @type {T} */ (// c
b) } = c;
class A extends /** @type {T} */ (a /* c */) {}
class A extends /** @type {T} */ ((a || b /* c */) /* d */) /* e */ {}

// Where the expression breaks, it still joins the operand, and the layout expects it there
x = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa && /* @__PURE__ */
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb();
x = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa || /* c */ /* @__PURE__ */
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb();
let events = opts.events || /** @type {PresenceEvents} */
({ state: "presence_state", diff: "presence_diff", more: "more" });
x = {
  children: /** @type {MultiCompiler} */
  (compiler).compilers.map((child) => child.options.stats, options),
  middleware: /** @type {NextHandleFunction} */
  ((req, res, next) => { next(); }),
};
x = typeof client !== "undefined" ? /** @type {Client} */
(__webpack_dev_server_client__) : /** @type {Client} */
(WebSocketClientWithALongName);
// No parens, no cast (compiled code drops them): placed the same
let events = opts.events || /** @type {PresenceEvents} */
{ state: "presence_state", diff: "presence_diff", more: "more" };
x = {
  children: /** @type {MultiCompiler} */
  compiler.compilers.map((child) => child.options.stats, options),
  middleware: /** @type {NextHandleFunction} */
  (req, res, next) => { next(); },
};
// A suppression behind a `,` ending its line is for the element before it
x = f(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  +  b, /* prettier-ignore */
cccccccccccccccccccccccccccccccccccccccccccccccccc  +  d);
