// @compilationMode:"infer"
export function Foo({ a, n, m }) {
  let x = 0;
  if (a) {
    x = 1;
  }
  const el = wrap(() => <Bar v={n} />);
  const Bar = pick(m);
  return (
    <p>
      {x}
      {el}
      <Bar v="direct" />
    </p>
  );
}
