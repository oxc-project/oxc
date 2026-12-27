// A line break inside an argument's cast parens is no blank line between the arguments
foo(
  arg,
  /** @type {T} */ (
    options
  ),
);
