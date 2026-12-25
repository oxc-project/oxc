const outer = {
  get a() {
    var _superprop_getA = () => super.a;
    return babelHelpers.asyncToGenerator(function* () {
      return _superprop_getA();
    });
  },
  set b(value) {
    var _superprop_setB = (_value) => super.b = _value;
    babelHelpers.asyncToGenerator(function* () {
      _superprop_setB(value);
    })();
  },
  c() {
    var _superprop_getC = () => super.c, _this2 = this;
    return babelHelpers.asyncToGenerator(function* () {
      const inner = { get d() {
        var _superprop_getD = () => super.d, _this = this;
        return babelHelpers.asyncToGenerator(function* () {
          return _superprop_getD().call(_this);
        });
      } };
      return _superprop_getC().call(_this2, inner);
    })();
  }
};

