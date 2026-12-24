function make(_method) {
  for (let i = 0; i < 2; i++) {
    var _Class_brand;
    use((_Class_brand = /* @__PURE__ */ new WeakSet(), class {
      constructor() {
        babelHelpers.classPrivateMethodInitSpec(this, _Class_brand);
      }
      read() {
        return babelHelpers.assertClassBrand(_Class_brand, this, _method2).call(this);
      }
    }));
    function _method2() {
      return _method(i);
    }
    function _get_value() {
      return i;
    }
    function _set_value(v) {
      i = v;
    }
    async function _load() {}
    function* _items() {}
  }
}
function strict() {
  "use strict";
  {
    var _C_brand = /* @__PURE__ */ new WeakSet();
    class C {
      constructor() {
        babelHelpers.classPrivateMethodInitSpec(this, _C_brand);
      }
    }
    function _method3() {}
  }
}
