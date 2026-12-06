// Calling `Date.now()` during render violates `react/purity`, but default
// compilation (`validateNoImpureFunctionsInRender: false`) must match upstream
// and keep `Date.now() < deadline` out of a memo block keyed only on `deadline`.
export function Countdown({ deadline }) {
  const isOpen = deadline != null && Date.now() < deadline;
  return <span data-open={isOpen} />;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Countdown,
  params: [{ deadline: 2000 }],
  sequentialRenders: [
    { deadline: 2000 },
    { deadline: 2000 },
    { deadline: null },
    { deadline: -1 },
  ],
};
