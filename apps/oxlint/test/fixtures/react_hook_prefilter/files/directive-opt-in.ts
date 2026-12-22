let count = 0;

export function OptInOnly() {
  "use memo";
  count = count + 1;
  return count;
}
