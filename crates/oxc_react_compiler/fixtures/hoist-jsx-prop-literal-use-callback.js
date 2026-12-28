import {createContext, useCallback, useContext} from 'react';
import {ValidateMemoization} from 'shared-runtime';

const ValueContext = createContext(null);

function Consumer({a}) {
  const ctx = useContext(ValueContext);
  return (
    <ValidateMemoization
      inputs={[a]}
      output={ctx}
      onlyCheckCompiled={true}
    />
  );
}

function Component({a, b}) {
  const render = useCallback(() => {
    return (
      <ValueContext value={{a}}>
        <span>{b}</span>
        <Consumer a={a} />
      </ValueContext>
    );
  }, [a, b]);

  return <div>{render()}</div>;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{a: 'x', b: 1}],
  sequentialRenders: [
    {a: 'x', b: 1},
    {a: 'x', b: 2},
    {a: 'y', b: 2},
    {a: 'y', b: 3},
  ],
};
