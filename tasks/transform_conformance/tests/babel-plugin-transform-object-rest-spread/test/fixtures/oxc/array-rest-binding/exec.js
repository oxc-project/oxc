const [first, ...{ 0: second, ...rest }] = [1, 2, 3];
expect(first).toBe(1);
expect(second).toBe(2);
expect(rest).toEqual({ 1: 3 });

const [...[{ ...nested } = { value: 4 }]] = [];
expect(nested).toEqual({ value: 4 });
