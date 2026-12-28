import { next } from "./values";
var E = /* @__PURE__ */ function(E) {
  E[E["A"] = 1] = "A";
  return E;
}(E || {});
E = function(E) {
  E[E["B"] = 2] = "B";
  E[E["C"] = next()] = "C";
  return E;
}(E || {});
