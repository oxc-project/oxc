export function pick(a: string | null, b: string): string[] {
  let x = 'x';
  let y = 'y';
  let z = 'z';
  // oxlint-disable-next-line typescript/prefer-nullish-coalescing
  return [x, y, z, a || b];
}
