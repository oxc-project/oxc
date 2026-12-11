// A legacy decorator on a lowered class field receives the field's key.
// Class fields are lowered by `transform-class-properties` here, before legacy
// decorators run, so the keys must survive the lowering.
const seenKeys: unknown[] = [];
function dec(_target: unknown, key: unknown) {
  seenKeys.push(key);
}

const CONST_KEY = "computed";
class Fields {
  @dec ident = 1;
  @dec "string-lit" = 2;
  @dec 42 = 3;
  @dec [CONST_KEY] = 4;
  @dec "uninit"!: number;
}

const fields = new Fields() as any;
expect(seenKeys).toEqual(["ident", "string-lit", 42, "computed", "uninit"]);
expect([fields.ident, fields["string-lit"], fields[42], fields.computed]).toEqual([1, 2, 3, 4]);
expect("uninit" in fields).toBe(true);
