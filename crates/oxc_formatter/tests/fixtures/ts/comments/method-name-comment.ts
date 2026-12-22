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
