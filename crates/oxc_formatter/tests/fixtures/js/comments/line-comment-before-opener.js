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

// DIVERGENCES.md#member-line-comment-indent
// Whatever follows is indented, with no break after the `=`
x = a // c
`b`;
x = a // c
(b, () => { c });
x = a
// c
[b];
x = a
// c
(b);
x = // first
a // second
[b];
x = a // c
[b].c.d();
x = a[b] // c
(d, () => { e });
x = a.b(() => { c }) // c
[d].e();
(callee // inner
) /* outer */ (value);

// In any group of a member chain
a.b().c()[d] // c
(e);
a()
// c
(b).c();
a[b]
// c
[d].e();
a[ // c
b][d].e();
a.b
// c
?.(d);
