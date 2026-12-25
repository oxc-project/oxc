// The `(` behind the comment is not an expression's: no cast
if /** @type {T} */ (a) b;
while /** @type {T} */ (a) b;
do b; while /** @type {T} */ (a);
switch /** @type {T} */ (a) {}
import /** @type {T} */ ("b");
f /** @type {T} */ (b);
new F /** @type {T} */ (b);
a?. /** @type {T} */ (b);
a() /** @type {T} */ (b);
a.if /** @type {T} */ (b);
f /** @type {T} */ (/** @type {U} */ (b));

// Casts
if (/** @type {T} */ (a)) b;
if (a) /** @type {T} */ (b).c = 1;
else /** @type {T} */ (b).c = 1;
export default /** @type {T} */ (b);
var a
/** @type {T} */ (b).c;
