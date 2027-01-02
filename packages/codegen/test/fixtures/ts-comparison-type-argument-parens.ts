(null < 356) > /a/;
(a < b) > `x`;
((a < b) < c) > /a/;
("hello" < false), null > /a/;
(a < b), c, d > /e/;
(x = a < b), c > /d/;
(a && b < c), d >> /e/;
(a ? b : c < d), e >>> /f/;
!(a < b), (c > /d/) && e;
(a < b), c > d || e, f > (g) ? h : i;
(a < b), c < d;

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
    (#p in (a < b)), c > /d/;
  }
}

(y = x => a < b), c > /d/;
(a < b), x => c > /d/;
(x => a < b), c > /d/;
(y = x => z => a < b), c > /d/;

(a < b), c | d > /e/;
(a < b), c & d > /e/;
(a < b | c), d > /e/;
(a < b & c), d > /e/;
(a < b) | c > d;
(a < b) | c > /d/;
(a < b) | c | d | e > /f/;
x | (a < b) | c > /d/;
x | (y & (a < b)) | c > /d/;
(a < b) & c & d & (e > /f/);
(x | a < b) | y | (c > /d/);
(x as T) | (a < b) | c > /d/;
(x as T) & (a < b) & (c > /d/);
x = a < b | c > d | e > f | g > h | i > j;

(a < b) & (c >> /d/);
(a < b) < (c >> /d/);
(a < b) < ((c >> /d/) << e);
(a < b), c < (d >> /e/);
(a < b), c < ((d >> /e/) << f);
(a < b) > (c || d);
(a < b) > as;
(a < b) > c;
(a < b), c > (-d).e;
(a < b), c > (!d)();
(a < b), c > (d + e) * f;
(a < b), c > (d + e).f;
(a < b), c > d.e + f;
(a < b), c > "d";
(a < b), c > true;
(a < b), c > new D();
(a < b), c > [d];
(a < b), c > d!;

(a as T) < b;
(a satisfies T) << b;
x as any < y;
x as X<Y> < y;
x as T[] < y;
x as T["k"] < y, (b > `t`)!;
x as [T] < y;
x as { a: T } < y;
x as { [K in T]: U } < y;
x as `a${T}` < y;
x as (T) < y;
x as typeof a<T> < y;
x as import("a").B<T> < y;
x as typeof import("a").B<T> < y, (b > `t`)!;
x as A | (() => T) < y;
x as A & (() => T) < y;
x as keyof T[] < y;
x as A | T[] < y;
x as A & T[] < y;
x as () => T[] < y;
x as new () => T[] < y;
x as T extends U ? V : W[] < y;
x as (v: any) => v is T[] < y;
(x as typeof a) < y;
(x as keyof T) < y;
(x as A | T) < y;
(x as A & T) < y;
(x as () => T) < y;
(x as new () => T) < y;
(x as T extends U ? V : W) < y;
(x as (v: any) => v is T) < y;

f((a < b), c > /d/);
new F((a < b), c > (d || e));
f(x, (a < b), ...y, c > /d/);
f(...(a < b), c > /d/);
f((a < b), ...(c > /d/));
f(([a] = x < y), c > /d/);
[(a < b), c > /d/];
[...(a < b), c > /d/];
[(a < b), c, d > /e/];
[x, (a < b), , c > /d/];
import((a < b), c > /d/);
!(a < b), c > d;
((a < b), c), d > /e/;
(a < b), (c, d > /e/);
d, b > (c < a), e >> /f/;
((a < b) < c), (d >> `t`) << e;
((a < b) < c) > [d], e > /f/;

for ((a < b), (c in d) > /e/; ; ) {}
for (y = x => (a < b), c > /d/; ; ) {}
