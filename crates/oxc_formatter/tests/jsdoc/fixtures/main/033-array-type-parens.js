/**
 * @param {Array<T & { name: string }>} a Intersection
 * @param {Array<A & B>} b Intersection
 * @param {Array<keyof T>} c Keyof
 * @param {Array<readonly T[]>} d Readonly array
 * @param {Array<T extends U ? A : B>} e Conditional
 * @param {Array<A | B>} f Union
 * @param {Array<string>} g No parentheses needed
 * @param {Array<Array<number>>} h Nested
 */
function f() {}

/**
 * @type {Array<T & U>}
 */
let t;

/**
 * @returns {Array<keyof T>} Array of keys
 */
function g() {}
