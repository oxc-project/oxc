// The comment ends its line before the `.`, the `[` or the `(`, it does not ride past what follows
x = a // c
  .b;
if (x) a // c
  .b;
x = a // c
  ?.b.d // e
  .f;
a // c
  .b.d().e();
x = (a // c
).b;
x = a // c
  [b];
x = a[ // c
  b];
x = a // c
  ?.[b];
new a // c
  (b);
new a( // c
  b);
new (a // c
)(b);
new a // c
;
a[b] // c
  (d, () => { e });
a.b[c] // c
  (d).e().f();
