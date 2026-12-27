function T0({value}) {
  return <span>0:{String(value)}</span>;
}

function T1({value}) {
  return <span>1:{String(value)}</span>;
}

function Component({a, b, initial, t16}) {
  const counter = {n: initial};
  let ticks = 0;
  do {
    ticks += 1;
  } while (counter.n-- > 0);

  const logical = {n: initial};
  const andVal = a && ++logical.n;
  const orVal = b || logical.n++;

  const nested = () => {
    const inner = () => (a ? ++logical.n : 0);
    return b ? ++logical.n + inner() : inner();
  };
  const nestedVal = nested();

  const helper = {
    step() {
      return a ? ++logical.n : 0;
    },
  };
  const methodVal = helper.step();

  const holder = {Comp: a ? T0 : T1};
  const jsx = a ? <holder.Comp value={++logical.n} /> : null;

  return (
    <div>
      {String(t16)}|{String(ticks)}|{String(counter.n)}|{String(andVal)}|
      {String(orVal)}|{String(nestedVal)}|{String(methodVal)}|
      {String(logical.n)}|{jsx}
    </div>
  );
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{a: true, b: false, initial: '2', t16: 100}],
  sequentialRenders: [
    {a: true, b: false, initial: '2', t16: 100},
    {a: true, b: true, initial: 1, t16: 200},
    {a: false, b: false, initial: '0', t16: 300},
  ],
};
