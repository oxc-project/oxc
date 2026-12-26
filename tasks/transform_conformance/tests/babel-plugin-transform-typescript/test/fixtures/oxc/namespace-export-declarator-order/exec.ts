namespace Values {
  export const { a } = { a: 1 }, b = Values.a + 1, [c] = [Values.b + 1];
}
expect([Values.a, Values.b, Values.c]).toEqual([1, 2, 3]);

namespace Values {
  export const d = Values.c + 1, { e } = { e: Values.d + 1 };
}
expect([Values.d, Values.e]).toEqual([4, 5]);
