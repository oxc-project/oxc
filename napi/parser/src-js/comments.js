// Multiple Rust nodes can become one ESTree node. Each list is already
// ordered. Only sort slots with contributions from both owners.
export function mergeComments(first, second) {
  if (!first) return second ?? null;
  if (!second) return first;
  for (const slot of ["leading", "trailing", "dangling"]) {
    const a = first[slot],
      b = second[slot];
    if (!a.length) first[slot] = b;
    else if (b.length) first[slot] = a.concat(b).sort((x, y) => x.start - y.start);
  }
  return first;
}
