// https://github.com/oxc-project/oxc/issues/31340
const first = (items) => items[0];

export function App() {
  const items = [];
  return <div>{Math.max(first(items))}</div>;
}
