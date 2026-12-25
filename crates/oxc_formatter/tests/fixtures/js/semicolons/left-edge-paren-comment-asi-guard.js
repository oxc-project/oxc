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
// Before the guard, a suppression keeps its target
a;
(// prettier-ignore
[a,   b]).c(  d  );
a;
(// prettier-ignore
[a,   b].e).c(  d  );
a;
(/* prettier-ignore */ [a,   b]).c(  d  );
// The ones in what it is for print once, with it
a;
(/* prettier-ignore */ (/* c */ []).x).y;
a;
(// prettier-ignore
/** @type {T} */ (/* c */ x).y).z();
// Behind the guard, an annotation keeps its target
a;
/* @__PURE__ */ (b || c)();
a;
(/* @__PURE__ */ [b].c());
a;
/* @__PURE__ */
[b].c();
