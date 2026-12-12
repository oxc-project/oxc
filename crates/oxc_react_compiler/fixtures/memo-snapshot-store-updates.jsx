// @compilationMode:"annotation" @validateNoFreezingKnownMutableFunctions
import { useEffect, useMemo, useSyncExternalStore } from 'react';

let snapshot = { value: 0 };
let storeVersion = 0;
const listeners = new Set();

function subscribe(listener) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

function read() {
  return snapshot;
}

function readVersion() {
  return storeVersion;
}

function update(value) {
  if (snapshot.value === value) return;
  snapshot = { value };
  storeVersion++;
  for (const listener of listeners) listener();
}

function useValue() {
  'use memo';
  const getSnapshot = useMemo(() => {
    let cachedVersion = -1;
    let cached;
    return () => {
      const version = readVersion();
      if (version !== cachedVersion) {
        cachedVersion = version;
        cached = read();
      }
      return cached;
    };
  }, []);
  return useSyncExternalStore(subscribe, getSnapshot, read);
}

function Fixture({ value }) {
  'use no memo';
  const current = useValue();
  useEffect(() => update(value), [value]);
  return <output>{current.value}</output>;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Fixture,
  params: [{ value: 0 }],
  sequentialRenders: [{ value: 0 }, { value: 0 }, { value: 1 }, { value: 1 }, { value: 0 }],
};
