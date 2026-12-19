// @validatePreserveExistingMemoizationGuarantees

import {useMemo} from 'react';

// The callback reads an optional chain followed by a method call inside a conditional,
// so the inferred dependency keeps the optional link (`query.data?.items`) and matches
// the source dependency list. The cache guard reads only the guard input
// (`query.data`), but the source list must not be rejected as more specific than the
// inferred dependency (https://github.com/oxc-project/oxc/issues/31523).
export function useItems(flag, query) {
  return useMemo(() => (flag ? query.data?.items.slice() : []), [
    flag,
    query.data?.items,
  ]);
}

export function useAndItems(flag, query) {
  return useMemo(() => (flag && query.data?.items.slice()), [
    flag,
    query.data?.items,
  ]);
}

const renders = [
  [true, {data: {items: [1, 2]}}],
  [true, {data: {items: [1, 2]}}],
  [false, {data: {items: [1, 2]}}],
  [true, {data: {items: [3, 4]}}],
  [false, {}],
];

export const FIXTURE_ENTRYPOINT = {
  fn: (args) => {
    'use no memo';
    return useItems(...args);
  },
  params: [renders[0]],
  sequentialRenders: renders,
};
