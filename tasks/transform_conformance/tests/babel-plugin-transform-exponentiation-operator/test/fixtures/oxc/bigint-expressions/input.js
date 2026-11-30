const B = BigInt(2);

a = B ** BigInt(254); // bail
b = BigInt(8) * B ** BigInt(3); // bail
c = BigInt(2) ** n; // bail
d = n ** -BigInt(3); // bail
e = n ** ~BigInt(3); // bail
f = (-BigInt(3)) ** n; // bail
g = n ** (2n); // bail
n **= BigInt(2); // bail

h = n ** +m; // transform
i = n ** BigInt.asIntN(64, m); // transform
j = n ** BigInt?.(2); // transform

function shadowed(BigInt) {
  return n ** BigInt(2); // transform
}
