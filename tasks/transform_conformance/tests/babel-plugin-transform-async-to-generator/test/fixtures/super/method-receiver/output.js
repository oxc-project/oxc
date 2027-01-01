class Child extends Parent {
  method() {
    var _superprop_getTag = () => super.tag,
      _superprop_get = (_prop) => super[_prop],
      _superprop_getCall = () => super.call,
      _superprop_getObject = () => super.object,
      _this = this;
    return babelHelpers.asyncToGenerator(function* () {
      (() => {}).call.bind(_superprop_getTag(), _this)`text ${1}`;
      (() => {}).call.bind(_superprop_get(key), _this)`text`;
      _superprop_getCall().call(_this, 1);
      _superprop_getObject().tag`text`;
    })();
  }
}
