// An end-of-line line comment right after `=`/`:` keeps its position
// (`= // c` + mandatory break). Known divergence, see DIVERGENCES.md#eol-comment-after-assign-colon:
// Prettier own-lines it for type aliases and union-valued property signatures,
// and flushes it past the member and its `;` for simple-typed ones
// (`simple: Value; // c`).
//
// The value behind the break is indented, as behind a variable's, a parameter's or a return type's `:`.

type Alias = // c
  "VALUE";

type AliasLiteral = // c
  { a: 1 };

type AliasUnion = // c
  | AmemberLongEnoughToMakeTheUnionTypeBreakIntoMultipleLines
  | BmemberLongEnoughToMakeTheUnionTypeBreakIntoMultipleLines;

interface I {
  simple: // c
  Value;
  union: // c
    | AmemberLongEnoughToMakeTheUnionTypeBreakIntoMultipleLines
    | BmemberLongEnoughToMakeTheUnionTypeBreakIntoMultipleLines;
}

// A single-line block ending the left side's line trails the left side
// (Prettier moves it across the operator, see DIVERGENCES.md#eol-comment-after-assign-colon)
type Deferred /* c */
= // d
  "VALUE";

type DeferredUnion<T> /* c */
= // d
  | "A" | T;

type DeferredIgnore /* c */
= // prettier-ignore
  "A"  |  "B";

// Own-line comments the left side defers lead the right-hand side, the line comment follows them in source order
type DeferredOwnLine
// c
= // d
  "VALUE";
