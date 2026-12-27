var _CONST_KEY;
const CONST_KEY = "computed";
_CONST_KEY = CONST_KEY;
class Fields {
  constructor() {
    babelHelpers.defineProperty(this, "ident", 1);
    babelHelpers.defineProperty(this, "string-lit", 2);
    babelHelpers.defineProperty(this, 42, 3);
    babelHelpers.defineProperty(this, CONST_KEY, 4);
    babelHelpers.defineProperty(this, "uninit", void 0);
  }
}
babelHelpers.decorate([dec], Fields.prototype, "ident", void 0);
babelHelpers.decorate([dec], Fields.prototype, "string-lit", void 0);
babelHelpers.decorate([dec], Fields.prototype, 42, void 0);
babelHelpers.decorate([dec], Fields.prototype, _CONST_KEY, void 0);
babelHelpers.decorate([dec], Fields.prototype, "uninit", void 0);
