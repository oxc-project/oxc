import {arrayPush, identity, mutate} from 'shared-runtime';

function Component({cond, value}) {
  const object = {value: cond ? 0 : []};
  mutate(object);
  const get = () => {
    const r = identity(object.value);
    if (typeof r === 'number') {
      r - 1;
    }
    return r;
  };
  const current = get();
  return typeof current === 'number' ? current : arrayPush(current, value);
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [],
  sequentialRenders: [
    {cond: false, value: 2},
    {cond: false, value: 3},
    {cond: true, value: 4},
  ],
};
