function read(): number { return E.A + 1; }
enum E { A = 1, B = read() }
expect(E.B).toBe(2);

function nested() {
  function value(): number { return Local.Start; }
  enum Local { Start = 3, End = value() + 1 }
  return Local.End;
}
expect(nested()).toBe(4);

namespace N {
  export enum Kind { A = 1, B = readKind() }
  function readKind(): number { return N.Kind.A + Kind.A; }
}
expect(N.Kind.B).toBe(2);
class Holder {
  value: number = Status.Initial;
}
enum Status { Initial = 3, Final = new Holder().value }
expect(Status.Final).toBe(3);
