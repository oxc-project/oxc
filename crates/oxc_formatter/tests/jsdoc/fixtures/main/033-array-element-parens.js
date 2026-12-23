/**
 * @param {Array<T & { name: string }>} a
 * @param {Array<keyof T>} b
 * @param {Array<readonly T[]>} c
 * @param {Array<T extends U ? A : B>} d
 * @param {Array<typeof x>} e
 * @param {Array<A | B>} f
 * @param {Array<(() => void) | (() => string)>} g
 * @param {Array<(A & B) | (C & D)>} h
 * @param {Array<(A | B) & (C | D)>} i
 * @param {Array<Array<A & B>>} j
 * @param {Map<string, Array<A & B>>} k
 * @param {...Array<A & B>} l
 * @param {Array<keyof(T)>} m
 * @param {Array<readonly[A, B]>} n
 * @returns {Array<keyof T>}
 */
function needed() {}

/**
 * @param {Array<string>} a
 * @param {Array<A.B>} b
 * @param {Array<Map<string, () => void>>} c
 * @param {Array<Array<number>>} d
 * @param {Array<[A, B]>} e
 * @param {Array<{ a: A & B }>} f
 * @param {Array<(A | B)>} g
 * @param {Array<import("a-b").C>} h
 * @param {Array<"a b">} i
 * @param {Array<T["a b"]>} j
 */
function notNeeded() {}

/** @type {Array<T & U>} */
let type;
