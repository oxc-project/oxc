// An own-line comment in a nested conditional type's dropped false type parens
// is deferred to what follows, as without the parens
type A = X extends Y ? (B extends C ? D : (E
// c
)) : G;

type B = A extends (B extends C ? D : (E
// c
)) ? F : G;
