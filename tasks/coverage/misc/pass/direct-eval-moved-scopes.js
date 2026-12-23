// Code containing a direct `eval` moves into a new scope.
async function f1() { for await (const x of eval("1")) { eval("2"); } }
async function f2() { for await (const x of y) eval("2"); }
function f3() { using x = eval("1"); }
function f4() { using x = y; eval("1"); }
function f5() { { using x = y; eval("1"); } }
function f6() { for (using x of y) eval("1"); }
function f7() { for (using x = y;;) eval("1"); }
function f9() { try { using x = y; } finally { eval("1"); } }
for (const { a = eval("1"), ...b } of c) {}
for (const { ...b } of c) eval("1");
for ({ a: d[eval("1")], ...e } of c) ;
try {} catch ({ a = eval("1"), ...b }) {}
async function g1() { eval("1"); }
async function* g2() { eval("1"); await 1; }
async function g3(x = eval("1")) {}
const g4 = async () => eval("1");
const g5 = async function () { eval("1"); };
const h1 = (a = eval("1")?.b) => {};
const h2 = (a = eval("1") ?? 2) => {};
const h3 = (a = (eval("1").b ??= 2)) => {};
const h4 = (a = b ?? eval("1")) => {};
const h5 = { async *m() { eval("1"); }, async n() { eval("1"); } };
class I1 { async m() { eval("1"); super.x; } async *n() { super.y; eval("1"); } #p() { eval("1"); } o() { this.#p(); } }
class I2 { get #p() { return eval("1"); } o() { this.#p; } }
class I3 { static async #p() { eval("1"); } o() { I3.#p(); } }
const h6 = (a = (() => b)() ?? (() => c)()) => {};
