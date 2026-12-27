function f() { return 42; }
use(/* @__NOINLINE__ */ f(), /*#__NOINLINE__*/ ((f())));
const fn = () => /* @__NOINLINE__ */ ({ method() {} }).method();
