// A suppressed callee or object keeps the parens it needs
(a || b // prettier-ignore
)[c];
(a   ||   b // prettier-ignore
)(c);
new (factory() // prettier-ignore
)(x);
// A suppressed parameter list
function f
// prettier-ignore
( a,b ) {}
class A { f /* prettier-ignore */ ( a,b ) {} }
new A
// c
(/* d */);
new A // c
();
