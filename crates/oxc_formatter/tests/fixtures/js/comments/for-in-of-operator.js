// DIVERGENCES.md#head-body-comment-relocation
for (x
// c
in y);
for (x in /* c */ // d
y);
for (x /* c */ in // d
y);
for (x // c
in /* d */ y);
for (x in
// c
y);
for (const a // c
  of [
  // d
]) {}
for (const a of // c
  [
  1,
]) {}
for (const a of ( // c
  b || c).d) {}
for (a of // prettier-ignore
b(1,2)) {}
for (a of
/* c */
b) {}
for (a of
/* c */ b) {}
for await (const { a, b } // c
  of d) {}
for (a of ( // c
b // d
)) {}
