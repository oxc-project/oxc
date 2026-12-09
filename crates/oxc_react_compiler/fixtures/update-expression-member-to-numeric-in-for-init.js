// Member `++`/`--` in `for` initializers lowers through promoted temporaries
// that must be hoisted out of the `for` header while preserving user loop
// declarations, `const`/`let` kinds, and ToNumeric semantics.
function Component({initial}) {
  const counter = {
    a: initial,
    b: initial,
    c: initial,
    d: initial,
    e: initial,
    f: initial,
    g: initial,
  };
  let sum = 0;
  for (let i = counter.a++; i < 3; i++) {
    sum += i;
  }
  for (let i = 0, j = ++counter.b; i < 2; i++) {
    sum += i + j;
  }
  for (let t0 = counter.c++; t0 < 2; t0++) {
    sum += t0;
  }
  for (const k = counter.d++; sum < 20; sum += 10) {
    sum += k;
  }
  for (let [a, b] = [counter.e++, 1]; a < 2; a++) {
    sum += a + b;
  }
  for (let unused = counter.f++, y; sum < 25; sum += 10) {
    y = 2;
    sum += y;
  }
  for (let unused = counter.g++, y = initial ? 1 : 2; sum < 30; sum += 10) {
    sum += y;
  }
  return (
    <div>
      {String(sum)}|{String(counter.a)}|{String(counter.b)}|{String(counter.c)}|
      {String(counter.d)}|{String(counter.e)}|{String(counter.f)}|{String(counter.g)}
    </div>
  );
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{initial: 0}],
  sequentialRenders: [{initial: 0}, {initial: '1'}],
};
