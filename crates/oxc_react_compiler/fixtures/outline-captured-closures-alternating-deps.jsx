import {Stringify} from 'shared-runtime';

function Component({a, b}) {
  const readA = () => a;
  const readB = () => b;
  return <Stringify onClick={() => [readA(), readB()]} shouldInvokeFns={true} />;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{a: 'a1', b: 'b1'}],
  sequentialRenders: [
    {a: 'a1', b: 'b1'},
    {a: 'a2', b: 'b1'},
    {a: 'a2', b: 'b2'},
    {a: 'a3', b: 'b2'},
  ],
};
