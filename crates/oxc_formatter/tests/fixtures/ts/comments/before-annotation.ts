// A comment before a type annotation's `:`, ending its line or not
let a /* c */
: B;
let b /* c */ : B;
let c
/* c */
: B;
const { d } /* c */ : B = c;
function f(this /* c */ : A, a /* c */
: B, b? /* c */
: B) {}
const g = (a) /* c */ : R => a;
type T = { a /* c */
: B, m() /* c */ : R, [k: string] /* c */
: B };
class C { p /* c */
: P }
// Before the `<` of a class or an interface
class D /* c */
<T> {}
class E /* c */ <T> extends F {}
interface I /* c */
<T> {}
// The operand of a prefix update is in parens only where it breaks
++/* c */
a;
++// c
a;
// An own-line comment before the `;` of a consequent
if (a) b()
// c
; // d
else c();
// One waiting for the end of the line, with another behind the `:`
let f // c
: /* d */ B;
