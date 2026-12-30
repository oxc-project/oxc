class Child extends Parent {
  method() {
    var _superprop_getTag = () => super.tag,
      _superprop_get = (_prop) => super[_prop],
      _superprop_getCall = () => super.call,
      _superprop_getObject = () => super.object,
      _this = this;
    return babelHelpers.asyncToGenerator(function* () {
      _superprop_getTag().bind(_this)`text ${1}`;
      _superprop_get(key).bind(_this)`text`;
      _superprop_getCall().call(_this, 1);
      _superprop_getObject().tag`text`;
    })();
  }
}
