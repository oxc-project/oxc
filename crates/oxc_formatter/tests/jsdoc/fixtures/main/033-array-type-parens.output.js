/**
 * @param {(T & { name: string })[]} a Intersection
 * @param {(A & B)[]} b Intersection
 * @param {(keyof T)[]} c Keyof
 * @param {(readonly T[])[]} d Readonly array
 * @param {(T extends U ? A : B)[]} e Conditional
 * @param {(A | B)[]} f Union
 * @param {string[]} g No parentheses needed
 * @param {number[][]} h Nested
 */
function f() {}

/** @type {(T & U)[]} */
let t;

/** @returns {(keyof T)[]} Array of keys */
function g() {}
