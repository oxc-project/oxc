export function useC(cond: boolean) {
  if (cond) {
    React // ns
      .useState(0);
  }
}
