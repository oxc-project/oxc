class Child extends Parent {
  method() {
    var _superprop_setValue = (_value) => (super.value = _value),
      _superprop_getValue = () => super.value,
      _superprop_getCall = () => super.call,
      _superprop_getTag = () => super.tag,
      _this = this;
    return babelHelpers.asyncToGenerator(function* () {
      var _super$value, _super$value2;
      _superprop_setValue(1);
      _superprop_setValue(_superprop_getValue() + 1);
      (_superprop_setValue(
        ((_super$value = _superprop_getValue()), (_super$value2 = _super$value++), _super$value),
      ),
        _super$value2);
      _superprop_getCall().call(_this, 1);
      (() => {}).call.bind(_superprop_getTag(), _this)`text`;
    })();
  }
}
