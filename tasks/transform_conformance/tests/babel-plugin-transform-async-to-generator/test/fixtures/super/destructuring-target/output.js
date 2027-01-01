class Child extends Parent {
  method() {
    var _superprop_setValue = (_value) => (super.value = _value),
      _superprop_set = (_prop, _value2) => (super[_prop] = _value2),
      _superprop_setRest = (_value3) => (super.rest = _value3);
    return babelHelpers.asyncToGenerator(function* () {
      [
        babelHelpers.toSetter(_superprop_setValue)._,
        babelHelpers.toSetter(_superprop_set, [key()])._,
      ] = source;
      ({
        value: babelHelpers.toSetter(_superprop_setValue)._ = 1,
        ...babelHelpers.toSetter(_superprop_setRest)._
      } = source);
      for (babelHelpers.toSetter(_superprop_setValue)._ of source);
      for (babelHelpers.toSetter(_superprop_set, [key()])._ in source);
    })();
  }
}
