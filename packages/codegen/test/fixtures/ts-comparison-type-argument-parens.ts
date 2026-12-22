(null < 356) > /a/;
(a < b) > `x`;
((a < b) < c) > /a/;
("hello" < false), null > /a/;
(a < b), c, d > /e/;
(x = a < b), c > /d/;
(a && b < c), d >> e;
(a ? b : c < d), e >>> f;
!(a < b), (c > d) && e;
(a < b), c > d || e, f > g ? h : i;
(a < b), c < d;

for ((a < b), (c in d) > e; ; ) {}

async function f() {
  (await a < b), c > /d/;
}

function* g() {
  (yield a < b), c > /d/;
}

class C {
  #p;
  m(a) {
    ((#p in a) < b), c > /d/;
    (a && #p in a), c > /d/;
  }
}

(y = x => a < b), c > /d/;
(a < b), x => c > /d/;
(x => a < b), c > /d/;
(y = x => z => a < b), c > /d/;
for (y = x => (a < b), c > /d/; ; ) {}

(a < b), c | d > /e/;
(a < b), c & d > /e/;
(a < b | c), d > /e/;
(a < b & c), d > /e/;
(a < b) | c > d;
(x | a < b) | y | (c > d);
(a < b) & (c >> d);
(a < b) < (c >> d);
(a as T) < b;
(a satisfies T) << b;
f((a < b), c > /d/);
new F((a < b), c > (d || e));
f(x, (a < b), ...y, c > /d/);
[(a < b), c > /d/];
[(a < b), c, d > /e/];
[x, (a < b), , c > /d/];
!(a < b), c > d;
((a < b), c), d > /e/;
(a < b), (c, d > /e/);
(a < b), c < (d >> /e/);
x as any < y;
x as X<Y> < y;
d, b > (c < a), e >> /f/;
((a < b) < c), (d >> `t`) << e;
