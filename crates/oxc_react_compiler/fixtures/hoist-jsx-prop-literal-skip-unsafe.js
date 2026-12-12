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

const CurrentCtx = createContext(null);
const OuterCtx = createContext(null);

function RememberCurrent({children}) {
  const value = useContext(CurrentCtx);
  return <OuterCtx.Provider value={value}>{children}</OuterCtx.Provider>;
}

function CompareCurrentAndOuter() {
  const outer = useContext(OuterCtx);
  const inner = useContext(CurrentCtx);
  return <span>{outer === inner ? 'same' : 'different'}</span>;
}

function Wrapper({render}) {
  return render();
}

function LazyWrapper({enabled, render}) {
  return enabled ? render() : null;
}

function TdzAncestorCapture({a}) {
  const makeRender = () => {
    const render = () => (
      <Ctx value={{x}}>
        <ReadCtx tag="tdz-ancestor" />
      </Ctx>
    );
    return render;
  };
  const render = makeRender();
  const x = a;
  return <Wrapper render={render} />;
}

function TdzDirectInnerCall({a}) {
  const outer = () => {
    const inner = () => (
      <Ctx value={{x}}>
        <ReadCtx tag="tdz-direct" />
      </Ctx>
    );
    return inner();
  };
  const x = a;
  return outer();
}

function TwoCallsSameRender({a}) {
  const render = (label, children) => (
    <CurrentCtx.Provider value={{a}}>
      <div data-label={label}>{children}</div>
    </CurrentCtx.Provider>
  );
  return render(
    'outer',
    <RememberCurrent>{render('inner', <CompareCurrentAndOuter />)}</RememberCurrent>,
  );
}

function LazyRenderProp({a, enabled}) {
  return (
    <LazyWrapper
      enabled={enabled}
      render={() => (
        <Ctx value={{a}}>
          <ReadCtx tag="lazy-render-prop" />
        </Ctx>
      )}
    />
  );
}

function ConditionalDirectCall({a, enabled}) {
  const render = () => (
    <Ctx value={{a}}>
      <ReadCtx tag="conditional-call" />
    </Ctx>
  );
  if (enabled) {
    return <div>{render()}</div>;
  }
  return null;
}

function LoopInsideHelper({a}) {
  const render = () => {
    const items = [];
    for (let i = 0; i < 2; i++) {
      items.push(
        <Ctx key={i} value={{a}}>
          <ReadCtx tag={`loop-${i}`} />
        </Ctx>,
      );
    }
    return <div>{items}</div>;
  };
  return render();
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
      <TdzAncestorCapture a={props.a} />
      <TdzDirectInnerCall a={props.a} />
      <TwoCallsSameRender a={props.a} />
      <LazyRenderProp a={props.a} enabled={props.enabled} />
      <ConditionalDirectCall a={props.a} enabled={props.enabled} />
      <LoopInsideHelper a={props.a} />
      <RefPropLiteral a={props.a} />
    </>
  );
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{a: 1, b: 2, base: {k: 3}, keyName: 'dyn', enabled: false}],
  sequentialRenders: [
    {a: 1, b: 2, base: {k: 3}, keyName: 'dyn', enabled: false},
    {a: 1, b: 4, base: {k: 3}, keyName: 'dyn2', enabled: true},
  ],
};
