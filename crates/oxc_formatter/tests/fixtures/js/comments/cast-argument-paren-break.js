// A line break inside an argument's dropped parens is no blank line between the arguments
foo(
  arg,
  /** @type {T} */ (
    options
  ),
);
