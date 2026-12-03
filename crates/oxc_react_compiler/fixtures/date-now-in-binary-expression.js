export function Countdown({ deadline }) {
  const isOpen = Date.now() < deadline;
  return <span data-open={isOpen} />;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Countdown,
  params: [{ deadline: 2000 }],
  sequentialRenders: [
    // `Date.now()` must be recomputed on every render, so `isOpen` flips once
    // the clock passes the deadline even though the props are unchanged.
    { deadline: 2000 },
    { deadline: 2000 },
  ],
};
