// These names are valid in sloppy-mode scripts, but not as strict-mode function binding ids.
var arguments;
arguments = async function (a) {
  return a;
};
var eval;
eval = async function (a) {
  return a;
};
var yield;
yield = async function (a) {
  return a;
};
var await;
await = async function (a) {
  return a;
};

expect(arguments.name).toBe("arguments");
expect(arguments.length).toBe(1);
expect(eval.name).toBe("eval");
expect(eval.length).toBe(1);
expect(yield.name).toBe("yield");
expect(yield.length).toBe(1);
expect(await.name).toBe("await");
expect(await.length).toBe(1);

// script_template ignores a returned Promise, so only assert returned values synchronously.
expect(typeof arguments(5).then).toBe("function");
expect(typeof eval(6).then).toBe("function");
expect(typeof yield(7).then).toBe("function");
expect(typeof await(8).then).toBe("function");