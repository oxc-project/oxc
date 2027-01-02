// https://github.com/terser/terser/blob/v5.37.0/test/sandbox.js

import vm from "vm";

function safe_log(arg, level) {
  if (arg) {
    switch (typeof arg) {
      case "function":
        return arg.toString();
      case "object":
        if (/Error$/.test(arg.name)) return arg.toString();
        arg.constructor.toString();
        if (level--) {
          for (var key in arg) {
            if (!Object.getOwnPropertyDescriptor(arg, key).get) {
              arg[key] = safe_log(arg[key], level);
            }
          }
        }
    }
  }
  return arg;
}

var FUNC_TOSTRING = `
    [ Array, Boolean, Error, Function, Number, Object, RegExp, String].forEach(function(f) {
        f.toString = Function.prototype.toString;
    });
    Function.prototype.toString = function() {
        var id = 100000;
        return function() {
            var n = this.name;
            if (!/^F[0-9]{6}N$/.test(n)) {
                n = "F" + ++id + "N";
                ${
                  Object.getOwnPropertyDescriptor(Function.prototype, "name").configurable
                    ? 'Object.defineProperty(this, "name", { get: () => n });'
                    : ""
                }
            }
            return "function " + n + "() {...}";
        }
    }();
`;

export function run_code(code, prepend_code = "") {
  const calls = [];
  const global = {
    console: {
      log(...args) {
        calls.push(args.map((arg) => safe_log(arg, 3)));
      },
    },
    id: (x) => x,
    leak: () => {},
    pass: () => global.console.log("PASS"),
    fail: () => global.console.log("FAIL"),
  };
  global.global = global;
  vm.runInNewContext(
    [FUNC_TOSTRING, "!function() {", prepend_code + code, "}();"].join("\n"),
    global,
  );
  return calls;
}
