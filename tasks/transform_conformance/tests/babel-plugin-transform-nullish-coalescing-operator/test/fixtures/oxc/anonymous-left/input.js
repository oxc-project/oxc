const fn = function () {} ?? fallback;
const arrow = ((a) => a) ?? fallback;
const generator = (function* () {}) ?? fallback;
const C = (class {}) ?? fallback;
const named = function original() {} ?? fallback;
function f(value = (() => 0) ?? fallback) {
  return value.name;
}
