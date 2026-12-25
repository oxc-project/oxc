type A = {
  [K in B]: C };
type A = {
  a: B };
type A = {
  readonly [K in B as D]?: C };
type A = { [K in B]: C };
type A = {
  /* c */ [K in B]: C };
type A = {
  // c
  [K in B]: C };
type A = { a: {
  [K in B]: C } };
type A = {
  [Key in ObjectKeys]: ChoiceMap<ReallyLongName, OtherReallyLongName, AnotherReallyLongName, LastName> };
const a = f<{
  [Key in ObjectKeys]: ChoiceMap<ReallyLongName, OtherName, LastName> }>();
