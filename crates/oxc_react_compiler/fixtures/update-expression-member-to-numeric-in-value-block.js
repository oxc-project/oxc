// `++`/`--` on a member inside a value block (a ternary arm) must keep the
// component compiling (gh-30982) while preserving ToNumeric semantics: a string
// becomes a number and a BigInt stays a BigInt, unlike the upstream lowering
// `obj.p = obj.p + 1` (gh-27424).
function Component({c, initial}) {
  const counter = {current: initial};
  const before = c ? counter.current++ : 0;
  const after = c ? ++counter.current : 0;
  return (
    <div>
      {typeof before}:{String(before)}|{typeof after}:{String(after)}|
      {String(counter.current)}
    </div>
  );
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{c: true, initial: '5'}],
  sequentialRenders: [
    {c: true, initial: '5'},
    {c: true, initial: 5n},
    {c: true, initial: 1.5},
    {c: false, initial: '5'},
  ],
};
