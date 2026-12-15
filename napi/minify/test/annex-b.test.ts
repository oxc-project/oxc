import { runInNewContext } from "node:vm";
import { describe, expect, it } from "vitest";

import { minifySync } from "../index";

function observe(code: string) {
  const output: unknown[][] = [];
  try {
    runInNewContext(code, { log: (...args: unknown[]) => output.push(args) });
  } catch (error) {
    output.push([(error as Error).name]);
  }
  return output;
}

const cases = {
  "overwritten pure function": `function test() { function f() {} { function f() { log(1); } } f(); } test();`,
  "overwritten arrow": `function test() { var f = () => {}; { function f() { log(1); } } f(); } test();`,
  "function-valued blocker": `function test() { var f = 1; { let f = () => {}; { function f() {} } } log(typeof f); } test();`,
  "labeled declaration": `function test() { var f = 2; { label: function f() {} } return typeof f; } log(test());`,
  "named function expression": `log((function f() { if (false) { function f() {} } return typeof f; })());`,
  "assignment before declaration": `function test() { var f = 0; { f = 1; function f() {} } log(f); } test();`,
  "existing script var": `var x = 42; { x(); function x() { log('foo'); } } log(typeof x);`,
  "conditional write": `function outer(c) { var f = 1; if (c) { function f() {} } return () => f; }
    log(typeof outer(true)(), typeof outer(false)());`,
  "later var": `function test() { { function f() {} } var f; return typeof f; } log(test());`,
  "sibling blocks": `{ function f() { return 1; } } { function f() { return 2; } } log(f());`,
  "lexical reassignment": `function test() { var f = 1; { function f() {} f = 2; } return typeof f; } log(test());`,
  "call before declaration": `function test() { f(); throw new Error('later'); if (true) { function f() {} } } test();`,
  "dead branch": `function test() { if (true) function f() {} else function g() {} return g; } log(test());`,
  "dead loop": `function test() { while (false) { function g() {} } return g; } log(test());`,
  "dead catch": `function test() { try {} catch (e) { function g() {} } return g; } log(test());`,
  "unreachable tail": `function test() { return g; { function g() {} } } log(test());`,
  "loop blocker": `function test() { var g = 1; for (let g of [2]) { function g() {} } return g; } log(test());`,
  "dead switch case": `function test() { switch (1) { case 1: break; case 2: { function g() {} } }
    g = 1; log(typeof g, globalThis.g === 1); } test();`,
  "switch lexical binding": `switch (1) { case 1: log(g()); break; case 2: function g() { return 2; } } log(typeof g);`,
  "later lexical blocker": `function test() { { function g() {} } let g = 1; return g; } log(test());`,
  "nested blocker": `{ let e; { function e() {} let x = 1; log(x); } } log('e' in globalThis);`,
  parameter: `function test(g) { { function g() {} } return g; } log(test(3));`,
  "default parameter": `function test(g = 4) { { function g() {} } return g; } log(test());`,
  arguments: `function test() { { function arguments() {} } return typeof arguments; } log(test());`,
  "arrow arguments": `function test() { return (() => { if (false) { function arguments() {} } return typeof arguments; })(); } log(test());`,
  "simple catch": `function test() { try { throw 1; } catch (g) { { function g() {} } log(g); } log(typeof g); } test();`,
  "destructured catch": `function test() { try { throw {g:1}; } catch ({g}) { { function g() {} } log(g); } log(typeof g); } test();`,
  "direct eval": `function test() { { function g() {} } return eval('typeof g'); } log(test());`,
  strict: `function test() { 'use strict'; { function f() {} } return typeof f; } log(test());`,
  "async and generator": `function test() { { async function f() {} function* g() {} } log(typeof f, typeof g); } test();`,
};

for (const mangle of [{ reserved: ["retained"] }, { keepNames: true }]) {
  it(`preserves constrained names with ${JSON.stringify(mangle)}`, () => {
    const input = `function test() { var retained; { function retained() {} } log(retained.name); } test();`;
    const result = minifySync("input.js", input, { module: false, compress: false, mangle });
    expect(result.errors).toEqual([]);
    expect(observe(result.code), result.code).toEqual(observe(input));
  });
}

for (const [compress, mangle] of [
  [true, false],
  [false, true],
  [true, true],
]) {
  describe(`Annex B compress=${compress} mangle=${mangle}`, () => {
    for (const [name, input] of Object.entries(cases)) {
      it(name, () => {
        const options = { module: false, compress, mangle };
        const result = minifySync("input.js", input, options);
        expect(result.errors).toEqual([]);
        expect(observe(result.code), result.code).toEqual(observe(input));
        const twice = minifySync("input.js", result.code, options);
        expect(twice.errors).toEqual([]);
        expect(twice.code).toBe(result.code);
      });
    }
  });
}
