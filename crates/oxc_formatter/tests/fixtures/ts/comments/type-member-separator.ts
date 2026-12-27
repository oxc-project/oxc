interface A { a: string; /* c */ }
interface B { a: string; /* c */ b: number; /* d */ }
type C = { a: string; /* c */ m(): void; /* e */ }
interface A { a: string /* c */
 b: number /* d */; c: x, /* e */
 m(): void; /* f */
 // g
 z: y; /* h */ // i
}
type F1 = { a: string; /* c */ }
type G = { a: string, /* c */ }
// DIVERGENCES.md#member-separator-comment-side
interface H { a() /* c */; b(): void /* c */; }
