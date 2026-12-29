const key = "picked";
const results = [];
for (const { [key]: picked, ...rest } of [{ picked: 1, extra: 2 }]) {
  const key = "extra";
  results.push([picked, rest[key]]);
}
expect(results).toEqual([[1, 2]]);

let value, other;
for ({ [key]: value, ...other } of [{ picked: 3, extra: 4 }]) {
  const key = "extra";
  results.push(key);
}
expect(value).toBe(3);
expect(other).toEqual({ extra: 4 });

const readers = [];
for (let { read = () => key, ...rest } of [{}, {}]) {
  let key = "inner";
  readers.push(read);
}
expect(readers.map(read => read())).toEqual(["picked", "picked"]);

for (const { picked, ...rest } of [{ picked: 5 }]) {
  const picked = 6;
  results.push(picked);
}
expect(results.at(-1)).toBe(6);
