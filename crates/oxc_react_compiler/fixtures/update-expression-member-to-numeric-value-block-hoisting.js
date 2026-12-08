function Component({a, b, initial}) {
  let x = 0;
  const getX = () => x;
  const o1 = {current: initial};
  const first = a ? (x = 1) + ++o1.current : 0;

  const o2 = {current: initial};
  const second = b ? ++o2.current : 0;

  const runInner = () => (a ? ++o2.current : 0);
  const third = runInner();

  return (
    <div>
      {String(first)}|{String(getX())}|{String(second)}|{String(third)}|
      {String(o2.current)}
    </div>
  );
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{a: true, b: true, initial: '5'}],
  sequentialRenders: [
    {a: true, b: true, initial: '5'},
    {a: true, b: false, initial: 10},
    {a: false, b: true, initial: '2'},
    {a: false, b: false, initial: '5'},
  ],
};
