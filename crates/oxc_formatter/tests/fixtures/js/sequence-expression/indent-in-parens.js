// DIVERGENCES.md#sequence-indent-in-parens
foo((aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()), d);
x = a ? (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()) : d;
(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()).c;
for (const a of (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb())) {}
foo((a, b), (c, () => { d }));
x = (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb());
x = {
  a: (// c
  a, b),
};
x = !(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb());

// Comments at both edges stay in it
x = (/* c */ aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb() /* d */).c;
foo((/** @type {T} */ (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa()), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()));
(/** @type {T} */ (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa()) || bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()).c;

// For the whole sequence once the inner parens are gone: verbatim, its block too
((/* prettier-ignore */ aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()).c;

// One behind the `)` is on its line, on a second pass too
x = a ? (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()) /* c */ : d;
x = (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()) // c
? c : d;

// Who indents already does it once
x = /** @type {T} */ (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb());
x = z || (// c
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb());
function f() {
  return aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb();
}
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb();
