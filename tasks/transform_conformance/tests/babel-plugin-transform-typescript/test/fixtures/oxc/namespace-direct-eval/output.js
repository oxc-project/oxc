let N;
(function (_N) {
  const x = _N.x = 1;
  console.log(x, eval("x"));
})(N || (N = {}));
