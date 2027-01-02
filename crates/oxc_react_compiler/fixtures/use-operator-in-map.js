import {createContext, use} from 'react';

const Items = createContext({});
const ids = ['first'];

function Component({value}) {
  return (
    <Items.Provider value={value}>
      <Dashboard />
    </Items.Provider>
  );
}

function Dashboard() {
  return (
    <div>
      {ids.map(id => (
        <span key={id}>{use(Items)[id]}</span>
      ))}
    </div>
  );
}

const a = {first: 'A'};
const b = {first: 'B'};
const c = {first: 'C'};

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{value: a}],
  sequentialRenders: [{value: a}, {value: a}, {value: b}, {value: c}, {value: a}],
};
