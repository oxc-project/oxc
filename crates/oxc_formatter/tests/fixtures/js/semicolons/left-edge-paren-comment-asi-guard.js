// Before the guard, where a second pass finds it
a;
((/* c */ a) || b).c;
a;
(// c
a || b).c;
a;
(/* @__PURE__ */ a() || b).c;
a;
(/** @type {T} */ (a) || b).c;
a;
/**
 * @type {T}
 */
(a).b;
