namespace E { export interface Shape {} }
enum E { A }
const original = E;
enum E { B = 1 }
expect(E).toBe(original);
expect(E).toEqual({ 0: "A", 1: "B", A: 0, B: 1 });

namespace F { export const x = 42; }
const existing = F;
enum F { A }
expect(F).toBe(existing);
expect(F).toEqual({ x: 42, 0: "A", A: 0 });
