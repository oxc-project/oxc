export type T = {
  method(await: string): void;
  new (await: string): T;
  (await: string): void;
  <await>(x: await): await;
  callback: (await: string) => void;
};
async function f() { type Local = { method(await: string): void }; }
