const x = a as {} in obj;
const y = a satisfies {} in obj;

type ComputedStringIn = { ["a" in obj]: number };
type ComputedThisIn = { [this in obj]: number };
type ReadonlyComputedStringIn = { readonly ["a" in obj]: number };
type ReadonlyComputedThisIn = { readonly [this in obj]: number };
