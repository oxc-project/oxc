import {Stringify} from 'shared-runtime';

// Reassigning one destructured prop (`size`) marks the whole destructure
// instruction `Let`. Sibling bindings (`a`, `b`) that are never reassigned must
// still be outlined to prevent V8 function-context retention across renders.
function Component({a, b, size}) {
  if (size == null) {
    size = 1;
  }
  const readA = () => a;
  const readB = () => b;
  return (
    <Stringify
      size={size}
      onClick={() => [readA(), readB(), b]}
      shouldInvokeFns={true}
    />
  );
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{a: 'a1', b: 'b1', size: null}],
  sequentialRenders: [
    {a: 'a1', b: 'b1', size: null},
    {a: 'a2', b: 'b1', size: 2},
    {a: 'a2', b: 'b2', size: null},
    {a: 'a3', b: 'b2', size: 3},
  ],
};
