import {useHook} from 'shared-runtime';

function Component({value}) {
  let offset;
  const add = n => n + offset;
  useHook(); // Keep add unmemoized by calling a hook before assigning offset.
  offset = value;

  return [1, 2].map(add);
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{value: 1}],
  sequentialRenders: [{value: 1}, {value: 1}, {value: 2}],
};
