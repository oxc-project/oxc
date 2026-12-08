// `++` on a member in loop tests (`for`/`while`) also lowers through value
// blocks (gh-30982): the test result binds to a promoted temporary whose
// `const` declaration must be hoisted instead of triggering
// "Cannot declare variables in a value block", while keeping ToNumeric
// semantics (gh-27424).
function Component({initial}) {
  const counter = {current: initial};
  let sum = 0;
  for (let i = 0; i < counter.current--; i++) {
    sum += i;
  }
  while (counter.current-- > 0) {
    sum += 1;
  }
  return (
    <div>
      {String(sum)}|{String(counter.current)}
    </div>
  );
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{initial: 5}],
  sequentialRenders: [{initial: 5}, {initial: '3'}, {initial: 2n}],
};
