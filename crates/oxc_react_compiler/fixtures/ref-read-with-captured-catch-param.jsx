// @validateRefAccessDuringRender @outputMode:"lint" @compilationMode:"infer" @panicThreshold:"none"
import {useRef} from 'react';

export function Counter({load, onError}) {
  const count = useRef(0);

  function refresh() {
    try {
      load();
    } catch (error) {
      queueMicrotask(() => onError(error));
    }
  }

  return <button onClick={refresh}>{count.current}</button>;
}
