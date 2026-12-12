// @validateNoImpureFunctionsInRender @outputMode:"lint" @compilationMode:"infer" @panicThreshold:"none"
import {useMemo} from 'react';

export function useDuringRender() {
  function later(n) {
    return n;
  }
  return useMemo(() => later(performance.now()), [later]);
}
