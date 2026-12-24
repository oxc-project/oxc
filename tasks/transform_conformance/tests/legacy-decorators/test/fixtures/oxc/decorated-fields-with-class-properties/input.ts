const CONST_KEY = "computed";
class Fields {
  @dec ident = 1;
  @dec "string-lit" = 2;
  @dec 42 = 3;
  @dec [CONST_KEY] = 4;
  @dec "uninit"!: number;
}
