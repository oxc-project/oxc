var _a$__proto__$b;
const simple = babelHelpers.setPrototypeOf(babelHelpers.objectSpread2({}, source), babelHelpers.getPrototypeOf({ __proto__: base }));
const mixed = babelHelpers.objectSpread2(babelHelpers.setPrototypeOf(babelHelpers.objectSpread2({}, source), babelHelpers.getPrototypeOf(_a$__proto__$b = {
  a: first(),
  "__proto__": proto(),
  b: last()
})), {}, _a$__proto__$b, rest);
const ordinary = babelHelpers.objectSpread2(babelHelpers.objectSpread2({}, source), {}, {
  ["__proto__"]: value,
  __proto__,
  __proto__() {}
});
