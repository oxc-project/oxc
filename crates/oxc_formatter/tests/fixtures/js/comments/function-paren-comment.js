// DIVERGENCES.md#left-edge-paren-comment: every comment in a function's kept parens stays inside
a = (
  /** @param {number} a */
  (a) => a
)();
(
  /**
   * @param {string} a
   */
  function (a) {}
)("x");
(// c
function () {}).call(1);
x = (// c
(a) => a).call(1);
x = (// c
(a) => a)`b`;
x = (// c
(a) => a)?.(1);
x = (// c
(a) => (b) => c)();
x = (// c
(a) => a) || b;
x = b || (// c
(a) => a);
x = (// c
(a) => a) ? b : c;
new (// c
function () {})();
x = (() => a // c
)();
x = (() => a
  // c
)();
x = (/* c */ () => a
  // d
)();
x = b || (() => a // c
);
x = b || (// c
(a) => a /* d */);
x = /* c */ (// d
(a) => a)();
x = (/** @type {T} */ (// c
function () {}))();
x = (// c
async (a) => a)().then((b) => b).catch((c) => c).finally();
function f() { return (// c
(a) => a)(); }
export default (// c
function () {})();

// The parens are dropped
x = (// c
function () {}).call(1);
// Block comments on the function's lines
(/* c */ function () {} /* d */)();
// Not for the call: outside the parens a bundler would drop it
x = (/* @__PURE__ */
function () {})();
// No parens of the function's own are kept
x = () => (
  // c
  () => a, b);
x = () => ((
  // c
  () => a), b);
x = () => (
  // c
  function () {}(), b);
for ((
  // c
  () => a), b;;) {}
o = {
  [// c
  function () {}()]: 1,
};
// An arrow chain that breaks
((aaaaaaaaaaaaaaaaaaaaaaaaaa) => (bbbbbbbbbbbbbbbbbbbbbbbbbbbbb) => cccccccccccccccccccccccccccc /* d */
)();
