var _ref, _ref2, _ref3, _ref4, _original;
const fn = (_ref = (0, function() {})) !== null && _ref !== void 0 ? _ref : fallback;
const arrow = (_ref2 = (0, ((a) => a))) !== null && _ref2 !== void 0 ? _ref2 : fallback;
const generator = (_ref3 = (0, (function* () {}))) !== null && _ref3 !== void 0 ? _ref3 : fallback;
const C = (_ref4 = (0, class {})) !== null && _ref4 !== void 0 ? _ref4 : fallback;
const named = (_original = function original() {}) !== null && _original !== void 0 ? _original : fallback;
function f(value = ((_ref5) => (_ref5 = (0, (() => 0))) !== null && _ref5 !== void 0 ? _ref5 : fallback)()) {
  return value.name;
}
