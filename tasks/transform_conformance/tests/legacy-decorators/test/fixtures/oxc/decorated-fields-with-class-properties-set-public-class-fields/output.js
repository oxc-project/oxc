var _CONST_KEY;
const CONST_KEY = "computed";
_CONST_KEY = CONST_KEY;
class Fields {
  constructor() {
    this.ident = 1;
    this["string-lit"] = 2;
    this[42] = 3;
    this[CONST_KEY] = 4;
    this["uninit"] = void 0;
  }
}
babelHelpers.decorate([dec], Fields.prototype, "ident", void 0);
babelHelpers.decorate([dec], Fields.prototype, "string-lit", void 0);
babelHelpers.decorate([dec], Fields.prototype, 42, void 0);
babelHelpers.decorate([dec], Fields.prototype, _CONST_KEY, void 0);
babelHelpers.decorate([dec], Fields.prototype, "uninit", void 0);
