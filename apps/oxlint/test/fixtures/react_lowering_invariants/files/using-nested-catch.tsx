export function Component() {
  using x = getRes();
  const f = () => {
    try {
      foo();
    } catch ({ a }) {
      bar(a);
    }
  };
  return <div onClick={f} />;
}
