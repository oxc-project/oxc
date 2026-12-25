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
// Numbers that fill the lines: each comment keeps its line once the array breaks
[-3, /* -1 -1 */
-1, /* -1 0 */
-5, /* -1 1 */
-7, /* 0 -1 */
0, /* 0 0 */
7, /* 0 1 */
5, /* 1 -1 */
1, /* 1 0 */
3 /* 1 1 */];
[0x000000, 0x111111, 0x222222, 0x333333, /* row 1 */
0x444444, 0x555555, 0x666666, 0x777777, /* row 2 */
0x888888, 0x999999, 0xaaaaaa, 0xbbbbbb, 0xcccccc, 0xdddddd, 0xeeeeee, 0xffffff, 0x000000, 0x111111, /* row 3 */
/* row 4 */ 0x222222, /* a */ 0x333333 /* b, */
, 0x444444, /* c */

0x555555, /* d, */ /* e */
/* f, */
0x666666];
f(a, [1, /* c */
2]);
f([1, 2, /* c */
+3, 0x000000, 0x111111, 0x222222, 0x333333, 0x444444, 0x555555, 0x666666, 0x777777, 0x888888, /* d */
]);
[1, 2, /* c */
];
// A cast comment joins the number
[1, /** @type {T} */
(2)];
// A line of comments keeps the next line below it: the first may be for that line
f(a, [1, /* row */
/* eslint-disable-next-line */ /* b */
2]);
f(a, /* row */
/* eslint-disable-next-line */ /* b */
c);
// An annotation is for the next one too
f(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, /* @__PURE__ */
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb());
f(a, /* @__PURE__ */
b() % c * d);
// But not a suppression, for the element before, nor behind the last one
f(a  +  b, /* @__PURE__ */ // prettier-ignore
c(  d));
f(() => { x; }, /* @__PURE__ */
);
// The blank line before one that goes inside parens stays between the arguments
f(a,

/* @__PURE__ */ b() && c || d);
// The number behind a long comment stays with the others
[
  1,
  // Step 2 of https://encoding.spec.whatwg.org/#index-big5-pointer: Use last pointer for U+2550, U+255E
  2, 3, 5,
];
