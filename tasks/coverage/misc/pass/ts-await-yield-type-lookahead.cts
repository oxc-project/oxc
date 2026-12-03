type await = "x";
type yield = "y";
type A = { x: 1 }[await];
type B = { y: 1 }[yield];
type C = true extends true ? await : never;
type D = true extends true ? yield : never;

async function* f(x: unknown, a: Promise<number>) {
  type E = { x: 1 }[await];
  type F = true extends true ? yield : never;
  const b = x as string ? await a : 0;
  const c = x as string ? yield 1 : 0;
}
