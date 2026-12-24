var _id_dec, _member_dec, _member_dec2, _member_dec3, _member_dec4, _member_dec5;
let _init, _babelHelpers$toPrope, _A;
_id_dec = [[void 0, dec]];
_member_dec = [[void 0, dec]];
_member_dec2 = [[void 0, dec]];
_member_dec3 = [[void 0, dec]];
_member_dec4 = [[void 0, dec]];
_babelHelpers$toPrope = babelHelpers.toPropertyKey(42);
_member_dec5 = [[void 0, dec]];
class A {
  constructor() {
    babelHelpers.defineProperty(this, "id", babelHelpers.runInitializers(_init, 12, this, 1));
    babelHelpers.runInitializers(_init, 15, this);
    babelHelpers.defineProperty(this, "first-name", babelHelpers.runInitializers(_init, 16, this, 2));
    babelHelpers.runInitializers(_init, 19, this);
    babelHelpers.defineProperty(this, "no-value", babelHelpers.runInitializers(_init, 20, this));
    babelHelpers.runInitializers(_init, 23, this);
    babelHelpers.defineProperty(this, "computed", babelHelpers.runInitializers(_init, 24, this, 3));
    babelHelpers.runInitializers(_init, 27, this);
    babelHelpers.defineProperty(this, _babelHelpers$toPrope, babelHelpers.runInitializers(_init, 28, this, 4));
    babelHelpers.runInitializers(_init, 31, this);
  }
}
_A = A;
_init = babelHelpers.decoratorStart(null);
babelHelpers.decorateElement(_init, 13, "static-name", _member_dec5, A);
babelHelpers.decorateElement(_init, 5, "id", _id_dec, A);
babelHelpers.decorateElement(_init, 5, "first-name", _member_dec, A);
babelHelpers.decorateElement(_init, 5, "no-value", _member_dec2, A);
babelHelpers.decorateElement(_init, 5, "computed", _member_dec3, A);
babelHelpers.decorateElement(_init, 5, _babelHelpers$toPrope, _member_dec4, A);
babelHelpers.decoratorMetadata(_init, A);
babelHelpers.defineProperty(A, "static-name", babelHelpers.runInitializers(_init, 8, _A, 5));
babelHelpers.runInitializers(_init, 11, _A);
