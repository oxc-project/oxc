import * as React from 'react';

const Label = React.createContext('');
const rows = [[1, 2], [3]];

function Component({label}) {
  return (
    <Label.Provider value={label}>
      <List />
    </Label.Provider>
  );
}

function List() {
  const renderRow = row => row.map(id => React.use(Label) + id);
  return rows.map(renderRow);
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{label: 'A'}],
  sequentialRenders: [{label: 'A'}, {label: 'A'}, {label: 'B'}, {label: 'A'}],
};
