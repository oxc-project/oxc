import {createContext, useContext} from 'react';
import {Stringify} from 'shared-runtime';

const Ctx = createContext(null);

function ReadCtx() {
  const value = useContext(Ctx);
  return <Stringify value={value} />;
}

function Component({a, label}) {
  function render() {
    'use no memo';
    return (
      <Ctx value={{a}}>
        <ReadCtx />
      </Ctx>
    );
  }
  return <div data-label={label}>{render()}</div>;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{a: 1, label: 'first'}],
  sequentialRenders: [
    {a: 1, label: 'first'},
    {a: 1, label: 'second'},
  ],
};
