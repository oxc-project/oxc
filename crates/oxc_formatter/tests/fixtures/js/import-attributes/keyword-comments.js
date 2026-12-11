// Comments around an import's or export's `with` (`assert`) keep their side of the keyword,
// and one in an empty `{}` stays inside (DIVERGENCES.md#head-body-comment-relocation)
import a from "a" /* name */ with /* with */ { type: "json" } /* attributes */;
import b from "b" // name
with { type: "json" };
import c from "c" with // with
{ type: "json" };
import d from "d" with

// with
{ type: "json" };
import e from "e" with { /* c */ };
import f from "f" with {
  // c
};
export * from "g" /* name */ with /* with */ { type: "json" };
export { h } from "h" /* name */ with /* with */ { type: "json" };
import "i" /* name */ assert /* assert */ { type: "json" };
