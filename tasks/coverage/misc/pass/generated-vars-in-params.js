// A temp var needed by a function's parameters is declared outside the function.
const f1 = ({ [a()?.b ?? "c"]: c } = {}) => {};
function f2({ [a() ?? "c"]: c }) {}
const f3 = ([b = a() ?? "c"]) => {};
function f4(b = [a() ?? "c"]) {}
function f5(b = (a() ?? "c")) {}
function f6(b = a()?.b.c) { return a()?.b ?? c; }
const f7 = (b = [a().b ??= 1, a().b **= 2, a()?.b()]) => b;
function f8({ [a()?.b]: b }, c = a()?.[b]) {}
const f12 = (b = (() => a)() ?? (() => c)()) => {};
const f9 = (b = a() ?? "c") => a() ?? "d";
function f10() { return (b = [a() ?? "c"]) => [a() ?? "d"]; }
{ const f11 = (b = [a() ?? "c"]) => {}; }

// Class temp vars.
(b = class { static x = 1; }) => {};
(b = class { static #x = 1; static y = this; }) => {};
({ [class { static x = 1; }.x]: b }) => {};
(b = class { #x = 1; y = this.#x; }) => {};
(b = class C { #m() {} n() { this.#m(); } }) => {};
(b = class C { #m() {} n() { this.#m(); } }) => { foo(); };
(b = class C { static #m() {} static n = C.#m(); }) => {};
(b = class { [a()] = 1; static [a()] = 2; }) => {};
(b = class extends S { x = 1; constructor(y = super()) { foo(y); } }) => {};
function g1(b = class { static x = 1; }, c = class { static x = 1; }) { return class { static x = 1; }; }
function g2(b = (c = class { static x = 1; }) => class { static x = 1; }) {}

// Async functions.
async (b = [a() ?? "c"]) => {};
async function h1(b = class { static x = 1; }) {}
async function* h2({ [a()?.b]: b }) {}
