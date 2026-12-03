export function Countdown({ deadline }) {
  const isOpen = deadline != null && Date.now() < deadline;
  return <span data-open={isOpen} />;
}

export const FIXTURE_ENTRYPOINT = {
  fn: Countdown,
  params: [{ deadline: 2000 }],
  sequentialRenders: [
    // The whole logical expression must stay out of any memo block keyed on
    // `deadline`; it reads the clock and has to be recomputed per render.
    { deadline: 2000 },
    { deadline: 2000 },
  ],
};
