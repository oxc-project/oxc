import {Stringify} from 'shared-runtime';

function Component({a, b}) {
  const objA = {
    read() {
      return a;
    },
  };
  const objB = {
    read() {
      return b;
    },
  };
  const objC = {
    click() {
      return [
        objA.read(),
        objB.read(),
        objA.read.prototype === undefined,
        objA.read.name,
      ];
    },
  };
  return <Stringify onClick={objC.click} shouldInvokeFns={true} />;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{a: 'a1', b: 'b1'}],
  sequentialRenders: [
    {a: 'a1', b: 'b1'},
    {a: 'a2', b: 'b1'},
    {a: 'a2', b: 'b2'},
  ],
};
