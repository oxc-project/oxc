// @compilationMode:"infer"
export function Foo({ a, n, m }) {
  if (!a) {
    return null;
  }
  const el = wrap(() => <Bar v={n} />);
  const Bar = pick(m);
  return (
    <p>
      {el}
      <Bar v="direct" />
    </p>
  );
}
