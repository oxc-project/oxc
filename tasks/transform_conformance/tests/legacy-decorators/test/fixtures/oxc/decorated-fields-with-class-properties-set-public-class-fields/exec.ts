// Same as `decorated-fields-with-class-properties`, but with the
// `setPublicClassFields` assumption (assignment semantics).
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
