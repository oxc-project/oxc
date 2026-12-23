"use strict"; // c
foo(b /* 1
2 */, () => {});

// The call's break already ended the comment's line
const ok = isValid(
  a, // c
) || fallback;
const x1 = foo(
  a, // c
).bar;
f(a // c
,) + b;

// Still waiting, what follows starts a line
x2 = (a // c
).b;
x3 = (a // c
) + b;
let [x4 = (a // c
).b] = c;
x5 = (b // c
); // d
function f() {
  return (a // c
  ); /* d */ // e
}
function f(a // c
= {
  b: 1
}) {}

// From another statement, it changes nothing
z; // c
foo(b /* x */ // d
, () => {});
z; // c
let { [/* key */ y]: y1 } = d;

// A block comment waiting behind the `,` is not passed either, with or without a line comment before
x8 = { a: 1, // c
b: (a
/* d */) /* e */,
};
x9 = { a: 1,
b: (a
/* d */) /* e */,
};
function g() {
  return (a // c
  ) /* d */;
}

// Behind a JSX attribute's `=`
x6 = <div a= // c
/* d */
{b} />;
x7 = <div a=/* prettier-ignore */ {a   +b} />;
x10 = <div a // c
= // d
{b} />;
