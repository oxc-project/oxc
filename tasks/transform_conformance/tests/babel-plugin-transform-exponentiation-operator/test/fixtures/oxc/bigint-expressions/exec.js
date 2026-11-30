const B = BigInt(2);
expect(B ** BigInt(10)).toBe(BigInt(1024));
expect(BigInt(8) * B ** BigInt(3)).toBe(BigInt(64));
expect(BigInt(3) ** B).toBe(BigInt(9));
expect((-BigInt(2)) ** BigInt(3)).toBe(-BigInt(8));
expect(B ** ~BigInt(-4)).toBe(BigInt(8));
expect(() => B ** -BigInt(1)).toThrow(RangeError);

let n = BigInt(3);
n **= BigInt(2);
expect(n).toBe(BigInt(9));

function shadowed(BigInt) {
  return 3 ** BigInt(2);
}
expect(shadowed(Number)).toBe(9);
