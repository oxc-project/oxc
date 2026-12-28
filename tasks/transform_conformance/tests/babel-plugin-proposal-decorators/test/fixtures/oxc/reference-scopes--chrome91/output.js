var _Derived_decorators, _superclass, _method_dec;
let _init3;
function fields() {
  var _babelHelpers$toPrope3;
  let _babelHelpers$toPrope, _babelHelpers$toPrope2, _babelHelpers$toPrope4, _babelHelpers$toPrope5, _babelHelpers$toPrope6, _0_accessor_storage;
  return _0_accessor_storage = /* @__PURE__ */ new WeakMap(), _babelHelpers$toPrope4 = _babelHelpers$toPrope = babelHelpers.toPropertyKey(key()), _babelHelpers$toPrope5 = _babelHelpers$toPrope3 = babelHelpers.toPropertyKey(_babelHelpers$toPrope2 = babelHelpers.toPropertyKey(key())), _babelHelpers$toPrope6 = _babelHelpers$toPrope3, class {
    constructor() {
      var _Class_decorators, _Class_decorators2;
      let _init, _Class, _init2, _Class2;
      babelHelpers.defineProperty(this, _babelHelpers$toPrope4, (_Class_decorators = [[void 0, dec]], _Class = (0, class {}), _init = babelHelpers.decoratorStart(null), _Class = babelHelpers.decorateElement(_init, 0, _babelHelpers$toPrope, _Class_decorators, _Class), (() => {})(), babelHelpers.runInitializers(_init, 1, _Class), _Class));
      babelHelpers.classPrivateFieldInitSpec(this, _0_accessor_storage, (_Class_decorators2 = [[void 0, dec]], _Class2 = (0, class {
        constructor() {
          babelHelpers.defineProperty(this, "value", void 0);
        }
      }), _init2 = babelHelpers.decoratorStart(null), _Class2 = babelHelpers.decorateElement(_init2, 0, _babelHelpers$toPrope2, _Class_decorators2, _Class2), babelHelpers.runInitializers(_init2, 1, _Class2), _Class2));
    }
    get [_babelHelpers$toPrope5]() {
      return babelHelpers.classPrivateFieldGet2(_0_accessor_storage, this);
    }
    set [_babelHelpers$toPrope6](value) {
      babelHelpers.classPrivateFieldSet2(_0_accessor_storage, this, value);
    }
  };
}
_Derived_decorators = [[void 0, dec]];
class Derived extends (_superclass = Base, class extends _superclass {}, _method_dec = [[void 0, dec]], _superclass) {
  constructor(..._args) {
    super(..._args);
    babelHelpers.runInitializers(_init3, 5, this);
  }
  method() {}
}
_init3 = babelHelpers.decoratorStart(_superclass);
babelHelpers.decorateElement(_init3, 1, "method", _method_dec, Derived);
Derived = babelHelpers.decorateElement(_init3, 0, "Derived", _Derived_decorators, Derived);
babelHelpers.runInitializers(_init3, 1, Derived);
