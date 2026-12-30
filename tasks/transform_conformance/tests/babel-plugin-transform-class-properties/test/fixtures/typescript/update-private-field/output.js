var _prop = /* @__PURE__ */ new WeakMap();
class C {
  constructor() {
    babelHelpers.classPrivateFieldInitSpec(this, _prop, 1);
  }
  method() {
    var _this$prop, _this$prop2, _this$prop3, _C$staticProp, _C$staticProp2, _C$staticProp3;
    babelHelpers.classPrivateFieldSet2(_prop, this, (_this$prop = babelHelpers.classPrivateFieldGet2(_prop, this), _this$prop2 = _this$prop++, _this$prop)), _this$prop2;
    babelHelpers.classPrivateFieldSet2(_prop, this, (_this$prop3 = babelHelpers.classPrivateFieldGet2(_prop, this), --_this$prop3));
    _staticProp._ = (_C$staticProp = _staticProp._, _C$staticProp2 = _C$staticProp--, _C$staticProp), _C$staticProp2;
    return _staticProp._ = (_C$staticProp3 = _staticProp._, ++_C$staticProp3);
  }
}
var _staticProp = { _: 1 };
