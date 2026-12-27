// A suppression comment between a head and its body is for the body
function f(a=1) // prettier-ignore
{g(1+2)}
o = {
  m(a=1) // prettier-ignore
  {g(1+2)},
  get m() // prettier-ignore
  {g(1+2)},
};
class A {
  m(a=1) // prettier-ignore
  {g(1+2)}
}
class A extends B // prettier-ignore
{ a=1 }
class A extends B /* prettier-ignore */ { a=1 }
while (a) // prettier-ignore
{g(1+2)}
label: // prettier-ignore
g(1+2)

// The one behind an `if` block is for the block
if (a) {g(1+2)} // prettier-ignore
else g(1+2)
if (a) {g(1+2)} /* c */ // prettier-ignore
else if (b) g(1+2)
if (a) {g(1+2)} /* prettier-ignore */
else g(1+2)
