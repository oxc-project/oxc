// Before a `.` or a `...`, in parens behind a `++`, and on its line before type arguments
x = [...
// c
a];
let [...
// c
b] = y;
type T = [...
// c
C];
x = ++
// c
a;
namespace A.
// c
B {}
x = Factory . first
// prettier-ignore
< string  |  number >;
x = import.
// c
meta;

// Behind a waiting line comment the parameters stay on their line
function f(a): a is // c
/* d */ B {}

// On its line it adds no parens, except behind a unary operator
++/* c */ a;
++(/* c */ a).b;
-/* c */ a;
class C implements A.
// c
B {}
interface C extends A.
// c
B {}
++((a as any) /* c */);
++(/* c */ a as any);
++
// c
(a as any);
--(a /* c */);
a /* c */--;
