// DIVERGENCES.md#conditional-type-extends-comments
// Comments after `extends` lead the extends type, in order, each keeping its line
type T1<Union> = (
  Union extends any ? (k: Union) => void : never
) extends // Infer the `Intersection` type since TypeScript represents the positional
// arguments of unions of functions as an intersection of the union.
(mergedIntersection: infer Intersection) => void
  ? Intersection & Union
  : never;
type T2<U> = U extends // a
// b
X ? I : never;
type T3<U> = U extends
// a
// b
X ? I : never;
type T4<U> = U extends // a
X ? I : never;

// Before the keyword they trail the check type; a block comment stays inline
type T5<U> = U /* a */ extends X ? I : never;
type T6<U> = U extends /* a */ X ? I : never;

// A line comment before the keyword joins the ones after it, in order (no break may precede `extends`)
type T7<U> = (U // before
) extends // after
X ? A : B;
// A suppressed check type keeps its parens
type T8<X> = (X extends A ? B : C // prettier-ignore
) extends D ? E : F;
