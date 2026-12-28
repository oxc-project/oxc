// DIVERGENCES.md#unary-cast-left-edge-parens
// A JSDoc cast at a unary argument's left edge takes the unary's own parens,
// as when the source puts the cast right after the operator
if (!(/** @type {DetachedRuleset} */ (detachedRuleset)).ruleset) {}
x = -(/** @type {number} */ (d)).length;
x = !(/** @type {D} */ (d)).a.b();
if (!/** @type {D} */ (d).ruleset) {}
if (!(/** @type {D} */ (d).ruleset)) {}

// Unchanged
x = !(/** @type {D} */ (d));
x = !foo(/** @type {D} */ (d));
x = (/** @type {D} */ (d)).ruleset;
