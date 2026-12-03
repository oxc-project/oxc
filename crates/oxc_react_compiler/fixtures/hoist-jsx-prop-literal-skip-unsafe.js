import {createContext, useContext} from 'react';
import {Stringify} from 'shared-runtime';

const Ctx = createContext(null);

function ReadCtx({tag}) {
  const value = useContext(Ctx);
  return <Stringify tag={tag} value={value} />;
}

function MutatedLocal({a}) {
  const render = () => {
    const obj = {a};
    obj.extra = 1;
    return (
      <Ctx value={obj}>
        <ReadCtx tag="mutated-local" />
      </Ctx>
    );
  };
  return <div>{render()}</div>;
}

function SpreadAndComputed({base, keyName, a}) {
  const render = () => (
    <>
      <Ctx value={{...base}}>
        <ReadCtx tag="spread" />
      </Ctx>
      <Ctx value={{[keyName]: a}}>
        <ReadCtx tag="computed" />
      </Ctx>
      <Ctx value={{get() { return a; }}}>
        <ReadCtx tag="method" />
      </Ctx>
    </>
  );
  return <div>{render()}</div>;
}

function ReassignedOuter({a, b}) {
  let x = a;
  const render = () => (
    <Ctx value={{x}}>
      <ReadCtx tag="reassigned-outer" />
    </Ctx>
  );
  x = b;
  return <div>{render()}</div>;
}

function MutatedOuter({a}) {
  const arr = [a];
  const render = () => (
    <Ctx value={{arr}}>
      <ReadCtx tag="mutated-outer" />
    </Ctx>
  );
  arr.push(99);
  return <div>{render()}</div>;
}

function HoistedFnDecl({a}) {
  const early = render();
  function render() {
    return (
      <Ctx value={{a}}>
        <ReadCtx tag="hoisted-fn" />
      </Ctx>
    );
  }
  return <div>{early}</div>;
}

function RefPropLiteral({a}) {
  const render = () => <div ref={{current: a}} />;
  return <div>{render()}</div>;
}

function Component(props) {
  return (
    <>
      <MutatedLocal a={props.a} />
      <SpreadAndComputed base={props.base} keyName={props.keyName} a={props.a} />
      <ReassignedOuter a={props.a} b={props.b} />
      <MutatedOuter a={props.a} />
      <HoistedFnDecl a={props.a} />
      <RefPropLiteral a={props.a} />
    </>
  );
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{a: 1, b: 2, base: {k: 3}, keyName: 'dyn'}],
  sequentialRenders: [
    {a: 1, b: 2, base: {k: 3}, keyName: 'dyn'},
    {a: 1, b: 4, base: {k: 3}, keyName: 'dyn2'},
  ],
};
