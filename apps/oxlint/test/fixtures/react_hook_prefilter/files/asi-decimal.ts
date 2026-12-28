// prettier-ignore
export function useD(cond: boolean) {
  if (cond) {
    const x = 1.
    React.useState(0);
    return x;
  }
}
