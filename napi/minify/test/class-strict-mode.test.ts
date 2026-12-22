import { runInNewContext } from "node:vm";
import { describe, expect, it } from "vitest";

import { minifySync } from "../index";

function captureOutput(code: string): unknown[][] {
  const output: unknown[][] = [];
  runInNewContext(code, { console: { log: (...args: unknown[]) => output.push(args) } });
  return output;
}

// Class code is strict, so it must not move into the sloppy mode code around the class.
describe("strict mode code of an unused class", () => {
  const cases: [string, string, unknown[]][] = [
    [
      "`this` of a function",
      "let out; class A { static [(out = (function () { return this === undefined; })(), 'k')] = 1 } console.log(out);",
      [true],
    ],
    [
      "`this` of a function in a class expression",
      "let out; (class { static [(out = (function () { return this === undefined; })(), 'k')] = 1 }); console.log(out);",
      [true],
    ],
    [
      "write to a frozen object",
      "const o = Object.freeze({ x: 1 }); let out = 'no throw'; try { class A { [(() => { o.x = 2; })()] = 1 } } catch { out = 'throws'; } console.log(out);",
      ["throws"],
    ],
    [
      "write to an undeclared variable",
      "let out = 'no throw'; try { class A { [undeclaredKey = 'k'] = 1 } } catch { out = 'throws'; } console.log(out);",
      ["throws"],
    ],
    [
      "write to an undeclared variable in `extends`",
      "let out = 'no throw'; const h = (fn) => { try { fn(); } catch { out = 'throws'; } return class {}; }; class A extends h(() => { undeclared = 1; }) {} console.log(out);",
      ["throws"],
    ],
    [
      "function in a block",
      "globalThis.f = 'global f'; const log = []; const g = (fn) => { fn(); return 'k'; }; class A { [g(() => { { function f() {} log.push(typeof f); } log.push(typeof f); })] = 1 } console.log(log.join());",
      ["function,string"],
    ],
    [
      "`arguments`",
      "let out; const g = (fn) => { fn(1); }; class A { [g(function (a) { a = 2; out = arguments[0]; })]() {} } console.log(out);",
      [1],
    ],
  ];

  for (const mangle of [false, true]) {
    it.each(cases)(`preserves %s, mangle=${mangle}`, (_name, code, expected) => {
      const result = minifySync("input.cjs", code, { mangle });
      expect(result.errors).toEqual([]);
      expect(captureOutput(code)).toEqual([expected]);
      expect(captureOutput(result.code)).toEqual([expected]);
    });
  }
});
