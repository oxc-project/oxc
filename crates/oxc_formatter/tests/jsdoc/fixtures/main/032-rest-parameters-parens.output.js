/**
 * @param {...(A | B)} a Union
 * @param {...(A & B)} b Intersection
 * @param {...(() => void)} c Function
 * @param {...(new () => Foo)} d Constructor
 * @param {...(keyof T)} e Keyof
 * @param {...(typeof x)} f Typeof
 * @param {...({ a: number } | null)} g Object union
 * @param {...(A | B)} h Already has parentheses
 * @param {...A[]} i No parentheses needed
 */
function a() {}

/** @type {...(A | B)} */
let b;

/** @returns {...(A | B)} Rest type */
function c() {}
