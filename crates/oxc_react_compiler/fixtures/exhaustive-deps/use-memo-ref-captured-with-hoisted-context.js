// @validateExhaustiveMemoizationDependencies
// Unlike the TS implementation, which bails with `Todo: [PruneHoistedContexts]`,
// oxc preserves the scope of a `useMemo` callback that declares a context variable
// (here the hoisted `bump` referenced by `start`). A `useRef` ref captured by that
// callback is stable, so it must not be reported as a missing memoization dependency.
import {useMemo, useRef} from 'react';
import {Stringify} from 'shared-runtime';

function useActions(send) {
  const countRef = useRef(0);
  const actions = useMemo(() => {
    function start() {
      countRef.current = 1;
      bump();
    }
    function bump() {
      send(countRef.current);
    }
    return {bump, start};
  }, [send]);
  return actions;
}

function Component({count}) {
  const send = n => n + count;
  const actions = useActions(send);
  return <Stringify results={[actions]} />;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Component,
  params: [{count: 2}],
  sequentialRenders: [{count: 2}, {count: 3}],
};
