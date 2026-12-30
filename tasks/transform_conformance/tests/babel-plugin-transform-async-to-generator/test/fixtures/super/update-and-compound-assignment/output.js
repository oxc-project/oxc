class Child extends Parent {
  method() {
    var _superprop_getValue = () => super.value,
      _superprop_setValue = (_value) => (super.value = _value),
      _superprop_get = (_prop) => super[_prop],
      _superprop_set = (_prop2, _value2) => (super[_prop2] = _value2);
    return babelHelpers.asyncToGenerator(function* () {
      var _super$value, _super$value2, _super$value3, _key, _super$key, _super$key2, _key2, _key3;
      (_superprop_setValue(
        ((_super$value = _superprop_getValue()), (_super$value2 = _super$value++), _super$value),
      ),
        _super$value2);
      _superprop_setValue(((_super$value3 = _superprop_getValue()), --_super$value3));
      (_superprop_set(
        (_key = key()),
        ((_super$key = _superprop_get(_key)), (_super$key2 = _super$key++), _super$key),
      ),
        _super$key2);
      _superprop_setValue(_superprop_getValue() + (yield step()));
      _superprop_set((_key2 = key()), _superprop_get(_key2) ** 2);
      _superprop_getValue() ?? _superprop_setValue(1);
      _superprop_get((_key3 = key())) && _superprop_set(_key3, 1);
    })();
  }
}
