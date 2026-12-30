function* f(x = yield* y) {}
function g() {
  return _g.apply(this, arguments);
}
function _g() {
  _g = babelHelpers.wrapAsyncGenerator(function* (x = yield* y) {});
  return _g.apply(this, arguments);
}
