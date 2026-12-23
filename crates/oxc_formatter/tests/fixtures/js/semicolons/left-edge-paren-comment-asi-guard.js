// A line comment prints before the guard, where a second pass finds it. A block comment stays inside the parens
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
