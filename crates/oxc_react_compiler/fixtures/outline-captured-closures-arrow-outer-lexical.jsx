// @compilationMode:"infer"
import {Stringify} from 'shared-runtime';

// An arrow-function component appends outlined helpers to module scope, so a
// closure that references an enclosing function's binding stays inline while
// sibling closures without outer lexical references are outlined.
function makeComponent(secret) {
  const Component = ({a, b}) => {
    const readA = () => [a, secret];
    const readB = () => b;
    return (
      <Stringify onClick={() => [readA(), readB()]} shouldInvokeFns={true} />
    );
  };
  return Component;
}

const Configured = makeComponent('outer');

export const FIXTURE_ENTRYPOINT = {
  fn: Configured,
  params: [{a: 'a1', b: 'b1'}],
  sequentialRenders: [
    {a: 'a1', b: 'b1'},
    {a: 'a2', b: 'b1'},
    {a: 'a2', b: 'b2'},
  ],
};
