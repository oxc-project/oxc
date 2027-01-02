var _Derived;
var _Derived_brand = /* @__PURE__ */ new WeakSet();
class Derived extends Base {
  constructor(..._args) {
    super(..._args);
    babelHelpers.classPrivateMethodInitSpec(this, _Derived_brand);
  }
}
_Derived = Derived;
function _method() {
  return () => (() => {}).call.bind(babelHelpers.superPropGet(_Derived.prototype, "tag", this), this)`private`;
}
(() => {
  (() => {}).call.bind(babelHelpers.superPropGet(_Derived, "tag", _Derived), _Derived)`top`;
  if (enabled) (() => {}).call.bind(babelHelpers.superPropGet(_Derived, "tag", _Derived), _Derived)`nested`;
})();
babelHelpers.defineProperty(Derived, "run", () => (() => {}).call.bind(babelHelpers.superPropGet(_Derived, "tag", _Derived), _Derived)`arrow`);
