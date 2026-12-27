import {Stringify} from 'shared-runtime';

// Closures that forward-reference a later binding (TDZ) or capture a reassigned
// local must stay inline, while sibling closures with immutable captures are
// still outlined to isolate the component's function context.
function Component({a, b}) {
  const forward = () => target();
  const target = () => a;

  let mutated = a;
  const readMutated = () => mutated;
  mutated = a + 10;

  const readB = () => b;
  return (
    <Stringify
      onClick={() => [forward(), readMutated(), readB()]}
      shouldInvokeFns={true}
    />
  );
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{a: 1, b: 'b1'}],
  sequentialRenders: [
    {a: 1, b: 'b1'},
    {a: 2, b: 'b1'},
    {a: 2, b: 'b2'},
    {a: 3, b: 'b2'},
  ],
};
