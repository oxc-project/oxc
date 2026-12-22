// A class expression in a destructured parameter default is evaluated once per call, so each
// call gets its own decorator state.
const tag = (v) => () => () => v;

function objectPattern(v, { C = class { @tag(v) x = 0 } }) { return C; }
const A1 = objectPattern(1, {});
const A2 = objectPattern(2, {});
expect([new A1().x, new A2().x]).toEqual([1, 2]);

function arrayPattern(v, [C = class { @tag(v) x = 0 }]) { return C; }
const B1 = arrayPattern(1, []);
const B2 = arrayPattern(2, []);
expect([new B1().x, new B2().x]).toEqual([1, 2]);

const nested = (v, { a: [{ C = class { @tag(v) static x = 0 } }] }) => C;
const C1 = nested(1, { a: [{}] });
const C2 = nested(2, { a: [{}] });
expect([C1.x, C2.x]).toEqual([1, 2]);

function rest(v, ...[C = class { @tag(v) x = 0 }]) { return C; }
const D1 = rest(1);
const D2 = rest(2);
expect([new D1().x, new D2().x]).toEqual([1, 2]);
