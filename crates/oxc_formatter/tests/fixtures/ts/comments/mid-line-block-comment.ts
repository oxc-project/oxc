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
