class A { f // c
<T>(a) {} g // c
(a): void; }
interface I { f // c
(a): void; g /* c */ <T>(a): void }
function f // c
<T>(a) {}
declare function g // c
(a): void;
const { a }
  // c
  : A = b;
const { a: c } // c
  : A = b;
function f<T> // c
(a) { b }
class B { f<T> // c
(a) {} // d
}
interface J { f<T> // c
(a): void; }
x = f<T> // c
(a, () => { b });
new A<T> // c
(b); // d
f<A, B> // c
(a) // d
.b();
new A<T>;
