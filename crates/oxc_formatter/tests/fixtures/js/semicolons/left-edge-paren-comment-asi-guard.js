// A comment stays inside the parens, behind the guard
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
