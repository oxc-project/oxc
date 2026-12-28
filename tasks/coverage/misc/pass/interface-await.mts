export interface I { [await: string]: number }
export default interface J { [await: string]: number }
export interface K { f(await: string): void }
export interface L { f<await>(x: await): await }
async function f() { interface Local { f(await: string): void } }
