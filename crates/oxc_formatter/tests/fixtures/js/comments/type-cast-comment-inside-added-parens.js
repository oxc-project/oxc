// When the formatter adds parentheses around an expression whose
// leading JSDoc type cast comment binds to an inner expression,
// the comment must be printed inside the added parentheses;
// printing it outside would rebind the cast to the added parentheses
// and change the type semantics (issue #20182).
//
// NOTE: Prettier 3.9.5 prints the comment outside (and breaks the cast);
// every added-paren line deviates (DIVERGENCES.md#cast-comment-inside-added-parens).

// Cast binds to `(root)`; the `??` gets formatter-added parens in ternary branches.
var target = /** @type {ShadowRoot} */ (root).host
  ? /** @type {ShadowRoot} */ (root)
  : /** @type {Document} */ (root).head ??
    /** @type {Document} */ (root.ownerDocument).head;

// The corrected form is a fixed point.
var stable = x ? y : (/** @type {D} */ (b).head ?? c);

// Object expression as cast target.
var o = x ? y : /** @type {D} */ ({ a: 1 }).a ?? c;

// Sequence expression keeps the cast on its first element.
var p = (/** @type {D} */ (a), b);

// Return argument.
function w() {
  return x ? y : /** @type {P} */ (a).b ?? c;
}

// A cast applying to the whole parenthesized expression still prints before its parens.
var whole = x ? y : /** @type {D} */ (b.head ?? c);

// Hand-written paren sites follow the same rule:
// arrow body sequence with a leading cast comment,
const arrow = () => (/** @type {D} */ (a).b, x);

// while a return argument sequence takes no added parens: the cast stays as written.
function ret() {
  return (
    // c
    /** @type {D} */ (a).b, x
  );
}

// In parens that are dropped with nothing added, it leads the whole.
x = (
/** @type {D} */
(a) * b) + c;
x = (
/** @type {D} */
(a || b).c && d) ? e : f;

// The first element of a sequence keeps its own.
(/** @type {D} */ (a).b ??= c), 1;

// Whichever parens are around the target.
x = (
/** @type {D} */
(a) && b || c).z;
x =
/** @type {D} */
(a) * b % c * d;
for (; /** @type {D} */
(a) && b || c;) {}
/** @type {D} */ (a), b;

// A comment behind its `(` stays there.
x = (/** @type {D} */ (// c
a) && b) || c;
x = (/** @type {D} */ (
/* c */
a) || b).c;
x = /** @type {D} */ (// c
a.b)();
/** @type {D} */ (// c
a.b)++;
x = /** @type {D} */
(/** @type {E} */ (a)).b(1).c().d;

// Not in the parens of another node in the cast.
x = /** @type {D} */ (/* @__PURE__ */ (() => a())());
x = /** @type {D} */ (// c
a && b || c);
x = a ?
/* c */ /** @type {D} */
(b) : c;
