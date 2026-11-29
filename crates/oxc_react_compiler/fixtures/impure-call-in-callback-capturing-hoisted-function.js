// @validateNoImpureFunctionsInRender @outputMode:"lint" @compilationMode:"infer" @panicThreshold:"none"
import {useMemo} from 'react';
import {useFrame} from '@react-three/fiber';

// A callback passed to a hook runs at event time (per frame here), not during
// render, so calling an impure function inside it is safe. A function
// declaration is hoisted, so the helper's position relative to the callback
// must not change the verdict.

// The helper is declared after the callback that captures it.
export function useHoisted() {
  useFrame(() => {
    const now = performance.now();
    later(now);
  });
  function later(n) {
    console.log(n);
  }
}

// The same code with the helper declared before the callback.
export function useBefore() {
  function earlier(n) {
    console.log(n);
  }
  useFrame(() => {
    const now = performance.now();
    earlier(now);
  });
}

// An actual render-time call still reports impurity.
export function useDuringRender() {
  function later(n) {
    return n;
  }
  return useMemo(() => later(performance.now()), [later]);
}
