const _excluded = ["a"], _excluded2 = ["a"], _excluded3 = ["key"];
function f(_ref, _ref2 = void 0) {
  let { a } = _ref, x = babelHelpers.objectWithoutProperties(_ref, _excluded);
  let b = _ref2 === void 0 ? a : _ref2;
  return b;
}
function g(_ref3, b = ({ a }, b = a) => b) {
  let { a } = _ref3, x = babelHelpers.objectWithoutProperties(_ref3, _excluded2);
  return b;
}
const read = (_ref4, _ref5 = void 0) => {
  let { key } = _ref4, rest = babelHelpers.objectWithoutProperties(_ref4, _excluded3);
  let { [key]: value } = _ref5 === void 0 ? rest : _ref5;
  return value;
};
