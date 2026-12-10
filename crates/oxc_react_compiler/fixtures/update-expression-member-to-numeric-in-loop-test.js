// `++`/`--` on a member in loop tests and updates (`for`/`while`) lowers
// through value blocks whose promoted temporaries must be hoisted while
// keeping ToNumeric semantics.
function Component({initial}) {
  const counter = {current: initial};
  let sum = 0;
  for (let i = 0; i < counter.current--; i++) {
    sum += i;
  }
  while (counter.current-- > 0) {
    sum += 1;
  }
  const steps = {current: 0};
  for (; steps.current < 3; ++steps.current) {
    sum += steps.current;
  }
  return (
    <div>
      {String(sum)}|{String(counter.current)}|{String(steps.current)}
    </div>
  );
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{initial: 5}],
  sequentialRenders: [{initial: 5}, {initial: '3'}, {initial: 2n}],
};
