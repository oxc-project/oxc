import { Outer } from "mod";
function branches(x) {
  if (x) {}
  if (x) {}
}
function loops(xs) {
  while (xs.length) {}
  do {} while (xs.length);
  for (;;) {}
  for (const i in xs) {}
  for (const x of xs) {}
}
function merged(x) {
  let Before = /* @__PURE__ */ function(Before) {
    Before[Before["A"] = 1] = "A";
    return Before;
  }({});
  if (x) {}
  if (x) {}
  let After = /* @__PURE__ */ function(After) {
    After[After["B"] = 2] = "B";
    return After;
  }({});
  return [Before.A, After.B];
}
function references(x) {
  if (x) {}
  if (x) {}
  return [Outer, Missing];
}
