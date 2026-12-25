// DIVERGENCES.md#annotated-function-callee
function a() {
  return (/** @type {Fn} */
    function f(x) { return x; }(1));
}
x = (/** @type {Fn} */ function () { return 1; })(1);
x = new (/** @type {Fn} */ function () { this.a = 1; })();

// The parens a cast has in the source stay
x = /** @type {Fn} */ (function f(x) { return x; })(1);
// The parens the syntax needs too
(/** @type {Fn} */ function () { return 1; })();
x = (/** @type {Fn} */ (x) => x)(1);
// Any other comment
x = /* c */ function () { return 1; }();
