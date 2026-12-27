const value = "o";
const alias = value;
enum E {
  A = value,
  B = 1,
  C = alias,
}
enum E {
  D = A,
  F = E.C,
}
expect(E).toEqual({ A: "o", B: 1, 1: "B", C: "o", D: "o", F: "o" });

function shadow() {
  function read() {
    enum Local {
      A = value,
    }
    return Local;
  }
  const value = 2;
  return read();
}
expect(shadow()).toEqual({ A: 2, 2: "A" });
