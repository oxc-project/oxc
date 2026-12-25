// DIVERGENCES.md#type-own-line-comment

// Before a type annotation's `:`
let a
// c
: B;
class A {
  a
  // c
  : B;
  b()
  // c
  : C {}
}
interface A {
  a
  // c
  : B;
  b()
  /* c */
  : C;
}
function f(
  a
  // c
  : B)
// d
: C {}

// Behind an operator or a keyword
type T<
  U extends
  // c
  A =
  // d
  B> = U;
type T = {
  [K in
  // c
  A as
  // d
  B
  // e
  ]:
  // f
  C };
function f(a): a is
// c
B {}
import a =
// c
b.c;

// Around a `.`
type T = typeof a.
// c
b;
type T = A
// c
.B<C>;
namespace A // c
.B {}

// Before type parameters, an arrow's parameters and a cast's expression
type T // c
<U> = U;
x = <T,>
// c
(a) => b;
x = <A>
// c
b;

// Inside brackets and parens
type T = A[
// c
"b"];
type T = A[/* c */];
type T = (
// c
A | B)[];
let a: (
// c
A | B) & C;
type T = (
// c
A) & B;

// A suppression there is for the type in the parens
let a: (
// prettier-ignore
A<B,C>) & D;

// A union breaks and indents itself
type T<U extends
// c
A | B> = U;

// Not alone on its line, or not alone in the brackets
function f(a
/* c */ : B) {}
type T = [A[/* c */ /* d */]];
type T = & /* c */ (A | B);
type T = [a:
// c
B];

// One ending the line of the operator or the keyword stays there, the type is indented
let a: // c
B;
let a: // c
{ x: 1, y: 2 };
let a: /* c */
B;
type T = () => // c
X;
type T = keyof // c
X;
type T = {
  a:
  /** c */
  | "one";
};
function f(a: // c
B): // d
C {}

// No line break may precede the `is`
function f(a): a is /* a
b */ // c
B {}
// No space is left before the break
let h: typeof
// c
i;
type J<K> = K extends infer
// c
L ? L : never;
