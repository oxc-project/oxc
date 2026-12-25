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
// A cast's parens and a suppression comment on the left
for (/** @type {any} */ (obj.x /* c */) of xs) {}
for (/* prettier-ignore */ /** @type {any} */ (obj.x /* ) */) of xs) {}
for (const [a,b] // prettier-ignore
of items) {}
// One inside the dropped parens of the right side
for (x of (// prettier-ignore
source  (  )).items) {}

// Inside the parens of the right side it stays there, the left side does not claim it
for (const a of ( // c
b, c)) {}
for (a in (
/* c */
b, c)) {}
// A suppressed right side keeps the ones in its parens
for (a of /* prettier-ignore */ (// c
b).c) {}
// The head breaks at its parens for one breaking the line behind the keyword
for (const x of // c
foo.map((x) => { return x; })) { use(x); }
for (const x of
/** @type {T} */
(b)) use(x);
for (const x of /** @type {T} */ (// c
b)) use(x);
for (const x
/* c */ of b) use(x);
for (const x
/* a */ /* b */ of xs) {}
for (var
// c
a in b) {}
for (var a
// c
of b) {}
// The ones behind the right side stay in the head
for (x of // c
(a, b) // prettier-ignore
) use(  x  );
for (x of // c
(a /* e */) // d
) use(  x  );
