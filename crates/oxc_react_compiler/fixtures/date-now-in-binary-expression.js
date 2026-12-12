// Calling `Date.now()` during render violates `react/purity`, but default
// compilation (`validateNoImpureFunctionsInRender: false`) must match upstream
// and recompute it on every render instead of caching it behind a sentinel.
export function Countdown({ deadline }) {
  const isOpen = Date.now() < deadline;
  return <span data-open={isOpen} />;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Countdown,
  params: [{ deadline: 2000 }],
  sequentialRenders: [{ deadline: 2000 }, { deadline: 2000 }, { deadline: -1 }],
};
