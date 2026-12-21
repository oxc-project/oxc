// @validateNoFreezingKnownMutableFunctions
import {useHook} from 'shared-runtime';

function useFoo() {
  useHook(); // for inference to kick in
  const cache = new Map();
  const callback = () => {
    cache.set('key', 'value');
  };
  return callback;
}
