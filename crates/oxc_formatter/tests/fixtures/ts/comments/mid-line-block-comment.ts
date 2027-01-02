// `js/comments/mid-line-block-comment.js`, in types
let a: /* c */
Aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa<Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, Cccccccccccccccccccccccc>;
type K = keyof /* c */
A;
x = a as /* c */
B;
function f(a?: /* c */
B): a is /* d */
C {}

// Kept before the leading operator, which is no operand
type B = /** c */
| { aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: string }
| { bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb: string };
// Behind one that starts its line, as printed
type C =
  | /**
     * c
     */
    a
  | /* d */
    b;
type D =
  | aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
  | /**
     * b
     */
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb;
type E = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
  & /* b */
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb;
// Behind the `=` of an alias, each member of a union is on its line, as in what napi-rs generates
export type F = /** Keep all comments. */
'all'|
/** Remove all comments. */
'none';
// Behind every other token of a type
type G = typeof /* c */
a;
type H = B[/* c */
C];
type I = [/* c */
B, C];
type J = A</* c */
B>;
type K1 = B & /* c */
C;
type L = A extends /* c */
B ? C : D;
type M<T extends /* c */
U = /* d */
V> = () => /* e */
T;
x = <T> /* c */
a;
x = a satisfies /* c */
B;
import a = /* c */
b.c;
