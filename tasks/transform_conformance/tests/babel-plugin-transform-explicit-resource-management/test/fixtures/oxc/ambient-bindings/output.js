export { result };
try {
  var _usingCtx = babelHelpers.usingCtx();
  var resource = _usingCtx.u(acquire());
  var result = read(resource);
} catch (_) {
  _usingCtx.e = _;
} finally {
  _usingCtx.d();
}
