export type X = import(/* keep */ "pkg").Item;
type Options = typeof import(/* before */ "pkg" /* after */, { with: { type: "json" } });
export type Before = import /* keep */ ("pkg").Item;
export type Query = typeof /* keep */ import("foo").abc<string>;
export type After = import("pkg") /* keep */ .Item;
export type Name = import("pkg"). /* keep */ Item;
export type Qualified = import("pkg").Foo /* keep */ .Item;
export type Right = import("pkg").Foo. /* keep */ Item;
export type Deep = typeof import("abc", { with: { "resolution-mode": "import" } }) // outer
  . /** first */ Foo // left
  . /** middle */ Bar. // right
  Baz<string>;
