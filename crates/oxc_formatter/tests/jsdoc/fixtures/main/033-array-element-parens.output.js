/**
 * @param {(T & { name: string })[]} a
 * @param {(keyof T)[]} b
 * @param {(readonly T[])[]} c
 * @param {(T extends U ? A : B)[]} d
 * @param {(typeof x)[]} e
 * @param {(A | B)[]} f
 * @param {((() => void) | (() => string))[]} g
 * @param {((A & B) | (C & D))[]} h
 * @param {((A | B) & (C | D))[]} i
 * @param {(A & B)[][]} j
 * @param {Map<string, (A & B)[]>} k
 * @param {...(A & B)[]} l
 * @param {(keyof T)[]} m
 * @param {(readonly [A, B])[]} n
 * @returns {(keyof T)[]}
 */
function needed() {}

/**
 * @param {string[]} a
 * @param {A.B[]} b
 * @param {Map<string, () => void>[]} c
 * @param {number[][]} d
 * @param {[A, B][]} e
 * @param {{ a: A & B }[]} f
 * @param {(A | B)[]} g
 * @param {import("a-b").C[]} h
 * @param {"a b"[]} i
 * @param {T["a b"][]} j
 */
function notNeeded() {}

/** @type {(T & U)[]} */
let type;
