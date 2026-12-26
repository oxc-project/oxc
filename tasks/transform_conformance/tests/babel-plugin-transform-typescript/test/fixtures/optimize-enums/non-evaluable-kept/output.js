var Runtime = function(Runtime) {
  Runtime[Runtime["X"] = Math.random()] = "X";
  Runtime[Runtime["Y"] = 1 + Runtime["X"]] = "Y";
  Runtime[Runtime["One"] = 1] = "One";
  Runtime[Runtime["Z"] = Runtime.X + 1] = "Z";
  Runtime[Runtime["Nested"] = ((Runtime) => Runtime)(Runtime.Y)] = "Nested";
  return Runtime;
}(Runtime || {});
Runtime.X;
