// A comment ending its line behind a `,` stays behind it, whether the list breaks or not
f(a, /* c */
b);
f(a, /* c */ // d
b);
f(a /* c */, /* d */
b);
f(a, /* c */ b);
f(a, /* c */
);
f(() => { x; }, /* c */
b);
f(a, /* c */
() => { x; });
[a, /* c */
b];
[1, /* c */
2];
x = { a: 1, /* c */
b: 2, /* d */
};
x = { a, /* c */
};
const { a, /* c */
b } = c;
let a = 1, /* c */
b = 2;
x = (a, /* c */
b);
function g(a, /* c */
b) {}
enum E { A, /* c */
B }
type T = [A, /* c */
B];
type U = A<B, /* c */
C>;
function h<A, /* c */
B>() {}
import { a, /* c */
b } from "x";
export { a, /* c */
b };
class K implements A, /* c */
B {}
for (a, /* c */
b;;) {}
f(g, /* @__PURE__ */
h());
f(g, /** @type {T} */
(h));
x = [a, /* m
 n */
b];
x = { a: 1, /** doc of a */
b: 2 };
switch (a) { case (b, /* c */
d): }
enum F { A = "a", /* about A */
B = "b", /* about B */
}
x = { a: 1, /* about a */
b: 2, /* about b */
// end
c };
f(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, /* about a */
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, /* about b */
);
f(() => { x; }, b, /* c */
);
[a, /* c */
, b];
type V = import("x", /* c */
{ with: { "resolution-mode": "import" } }).A;
// Behind an element in parens or ending in a list of its own
f(g(a), /* @__PURE__ */
b());
f(g(a), /* c */
() => { x; });
[(a.b), /* c */
new C(b)];
f(a, b, /* a comment that is long enough to break the list of arguments it is in */);
