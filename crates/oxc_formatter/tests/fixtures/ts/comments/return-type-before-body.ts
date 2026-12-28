function f(a=1): T // c
{g(1+2)}
function f(a=1): T // prettier-ignore
{g(1+2)}
function f(a=1) // prettier-ignore
: A<B,C> {g(1+2)}
function f(a=1): A<B,C> // prettier-ignore
{g(1+2)}
class A {
  m(a=1): A<B,C> // prettier-ignore
  {g(1+2)}
  m(a=1): T // prettier-ignore
  {g(1+2)}
}
enum A // prettier-ignore
{ a=1 }
interface A // prettier-ignore
{ a:  1 }
namespace A // prettier-ignore
{ g(1+2) }
type T = A extends B ? // prettier-ignore
C<D,E> : F;

// A line comment from the parens of the head stays before the `{`
function f(a): (A // c
) {}
function g(a): (A | B // c
) { a; }
