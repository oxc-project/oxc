// DIVERGENCES.md#callee-arguments-gap-comment
// An own-line comment before a function's `(` stays there, as a call's
function f
/* c */
(a, b) {}
function g
// c
(a) {}
function h
/* c */
() {}
function i /* c */ (a) {}
class A {
  m
  /* c */
  (a) {}
}
function j
// c
({ a }) {}
function k
/* eslint-disable-next-line no-unused-vars */
(a) {}
const l = {
  m
  // c
  (a) {},
};
function o
// c
(aaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, ccccccccccccccccccccccccccccccccccccc) {}
