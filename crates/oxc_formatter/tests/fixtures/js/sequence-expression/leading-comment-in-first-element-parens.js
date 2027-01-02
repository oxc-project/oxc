// A comment inside the first element's dropped source parentheses leads the sequence:
// a same-line block comment stays inside the parentheses the output keeps (DIVERGENCES.md#kept-paren-comment-position),
// with a line or own-line one they print as a block
((/* c */ a), b);
((/* c1 */ /* c2 */ a), b);
((
  // own line
  a
), b);
const v = ((/* c */ a), b);

// A comment on a later element stays with that element
((a), /* c */ b);

// A cast comment keeps its target
(/** @type {T} */ (a), b);

// Arrow body: the comment leads the sequence and forces the body onto its own line
ret = () => ((/* c */ a), b);

// return keeps its argument parentheses; the comment stays inside them
function g() {
  return ((/* c */ a), b);
}

// for-init adds no parentheses
for ((/* c */ a), b; ; );
