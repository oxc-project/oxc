export function useA(cond: boolean) {
  if (cond) {
    // Initialize state.
    React.useState(0);
  }
}
