// @validateExhaustiveMemoizationDependencies
// Unlike the TS implementation, which bails with `Todo: [PruneHoistedContexts]`,
// oxc preserves the scope of a `useMemo` callback that declares a context variable
// (here the `label` local captured by `bump`). A `useRef` ref captured by that
// callback is stable, so it must not be reported as a missing memoization dependency.
import {useMemo, useRef} from 'react';
import {Stringify} from 'shared-runtime';

function useLabeledActions(send, loud) {
  const countRef = useRef(0);
  return useMemo(() => {
    let label = 'quiet';
    if (loud) {
      label = 'loud';
    }
    function bump() {
      send(countRef.current, label);
    }
    return {bump};
  }, [send, loud]);
}

function Component({count, loud}) {
  const send = (n, label) => `${label}:${n + count}`;
  const actions = useLabeledActions(send, loud);
  return <Stringify results={[actions]} />;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{count: 2, loud: false}],
  sequentialRenders: [
    {count: 2, loud: false},
    {count: 2, loud: true},
    {count: 3, loud: true},
  ],
};
