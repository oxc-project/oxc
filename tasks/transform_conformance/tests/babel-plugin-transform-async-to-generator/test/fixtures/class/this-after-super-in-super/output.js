let f;
class S {}
class C extends S {
  constructor(x) {
    var _this;
    super((super(), _this = this), this.x = x, f = function() {
      var _ref = babelHelpers.asyncToGenerator(function* () {
        return _this;
      });
      return function f() {
        return _ref.apply(this, arguments);
      };
    }());
    _this = this;
  }
}
