// DIVERGENCES.md#callee-arguments-gap-comment
class A extends B /* c */
<C> {}
class A2 extends B /* c */ <C> {}
class A3 extends B</* c */ C> {}
class A4 extends B // c
<C> {}
class A6 extends B
// @ts-expect-error
<C> implements I {}
class A1 extends B /* c */
<C> implements I {}
class A5 extends (B || C /* c */)<D> {}
interface B1 extends B /* c */
<C> {}
interface B2 extends B // c
<C>, D {}
class C1 implements B /* c */
<C>, D /* c */ <E> {}
class C2 implements B
/* c */
<C> {}
