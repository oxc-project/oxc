function build() {
  return (/** @type {Fn} */
    function stringify(x) { return x; }(1)
  );
}

const result = /** @type {Fn} */ (function f() { return value; })();
