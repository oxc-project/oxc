// https://github.com/oxc-project/oxc/issues/22795
const fn = (
  /*@__PURE__*/ require("node:path") as typeof import("node:path") & {
    matchesGlob?: unknown;
  }
).matchesGlob;
(/* @__PURE__ */ f())!.g();
(/* @__PURE__ */ f() as A).g();
x = (// c
a<T> || b).c;
