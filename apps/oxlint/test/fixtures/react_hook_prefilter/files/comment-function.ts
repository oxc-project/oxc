export function useB(cond: boolean) {
  if (cond) {
    // Call the hook function
    useState(0);
  }
}
