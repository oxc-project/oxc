import {createContext, useContext} from 'react';
import {ValidateMemoization} from 'shared-runtime';

const ConfigContext = createContext(null);

function Consumer({a, b}) {
  const ctx = useContext(ConfigContext);
  return (
    <ValidateMemoization
      inputs={[a, b]}
      output={ctx}
      onlyCheckCompiled={true}
    />
  );
}

function Wrapper({label, render}) {
  return (
    <div data-label={label}>
      {render()}
    </div>
  );
}

function Component({a, b, label}) {
  const outer = () => {
    const inner = () => {
      const value = {a, nested: [b, 1]};
      return (
        <ConfigContext value={value}>
          <Consumer a={a} b={b} />
        </ConfigContext>
      );
    };
    return inner();
  };

  return <Wrapper label={label} render={outer} />;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{a: 1, b: 2, label: 'first'}],
  sequentialRenders: [
    {a: 1, b: 2, label: 'first'},
    {a: 1, b: 2, label: 'second'},
    {a: 1, b: 3, label: 'second'},
    {a: 1, b: 3, label: 'third'},
  ],
};
