// Temp vars and private method helpers are declared in the statement list containing the class,
// which may not be the innermost scope containing it.
switch (x) { case 1: (class { #m() {} n() { this.#m(); } }); }
switch (x) { case 1: (class { [a()] = 1; }); }
for (let i = class { #m() {} n() { this.#m(); } };;) {}
for (let i = class { [a()] = 1; };;) {}
for (let i = class extends S { x = 1; constructor(y = super()) {} };;) {}
{ (class { static x = class { #m() {} n() { this.#m(); } }; }); }
() => class { static x = class { #m() {} n() { this.#m(); } }; };
(b = class { static x = class { #m() {} n() { this.#m(); } }; }) => {};
switch (x) { case 1: class C extends S { x = 1; constructor(y = super()) {} } }
switch (class { [a()] = 1; }) { }
{ (class { *#m() {} n() { this.#m(); } }); }
{ (class { async #m() {} n() { this.#m(); } }); }
{ (class { async *#m() {} n() { this.#m(); } }); }
{ (class { static #m() {} static n() { this.#m(); } get #o() {} set #o(v) {} p() { this.#o = this.#o; } }); }
function f() { "use strict"; { (class { #m() {} n() { this.#m(); } }); } }
switch (x) { case 1: (b = class { [a()] = 1; }) => {}; }
switch (x) { case 1: (b = class { #m() {} n() { this.#m(); } }) => {}; }
