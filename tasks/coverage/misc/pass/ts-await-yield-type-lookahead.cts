type await = "x";
type yield = "y";
type A = { x: 1 }[await];
type B = { y: 1 }[yield];
type C = true extends true ? await : never;
type D = true extends true ? yield : never;
