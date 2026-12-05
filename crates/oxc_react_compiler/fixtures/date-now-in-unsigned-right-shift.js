// Calling `Date.now()` during render violates `react/purity`, but default
// compilation (`validateNoImpureFunctionsInRender: false`) must treat `>>>`
// operands as primitive just like `>>` and `<<` so `Date.now()` is recomputed
// on every render instead of cached behind a sentinel.
export function Countdown({ deadline }) {
  const isOpen = (Date.now() >>> 0) < deadline;
  return <span data-open={isOpen} />;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Countdown,
  params: [{ deadline: 2000 }],
  sequentialRenders: [{ deadline: 2000 }, { deadline: 2000 }, { deadline: -1 }],
};
