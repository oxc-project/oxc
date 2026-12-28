"use strict";

let count = 0;

// No JSX, no hook call, and no opt-in directive, so the Oxlint gate skips it.
export function FormatRecord(input: number): number {
  "use strict";
  count = count + input;
  return count;
}

export function useMetric(a: number, b: number): number {
  "use strict";
  return a + b;
}
