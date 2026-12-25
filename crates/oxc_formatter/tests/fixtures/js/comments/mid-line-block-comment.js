// The break behind a block comment in the middle of a line is the layout's: each pair prints the same
// (FORMATTER_POLICY.md "Comment placement", E6)
x = /* c */
{ state: "presence_state", diff: "presence_diff", more: "more", others: [1, 2] };
x = /* c */ { state: "presence_state", diff: "presence_diff", more: "more", others: [1, 2] };

x = { children: /* c */
compiler.compilers.map((child) => child.options.stats, options, compiler.others) };
x = { children: /* c */ compiler.compilers.map((child) => child.options.stats, options, compiler.others) };

x = () => /* c */
({ state: "presence_state", diff: "presence_diff", more: "more", others: [1, 2] });
x = () => /* c */ ({ state: "presence_state", diff: "presence_diff", more: "more", others: [1, 2] });

function f() {
  return (/* c */
  a);
}

// Behind an operator it stays there: some tools bind it to what follows
x = Number.MAX_SAFE_INTEGER || /* istanbul ignore next */
9007199254740991;
x = Number.MAX_SAFE_INTEGER ?? /* istanbul ignore next */ 9007199254740991;
x = a > /* c */
b;
x = a in /* c */
b;
x = a >> /* c */
b / /* d */
c;
x = a ? /* istanbul ignore next */
b : /* c */
d;

// And a keyword
async () => { await /* c */
new /* d */
Promise((resolve) => resolve()); };
for (const a of /* c */
b) {}
class A extends /* c */
B {}

// And every other one
x = a ^ /* c */
b % /* d */
c;
x = a * /* c */
b ** /* d */
c;
x = a - /* c */
b + /* d */
c;
x = a ?? /* c */
b;
x = a < /* c */
b;
x += /* c */
a === /* d */
b;
x = a instanceof /* c */
B;
x = [typeof /* c */
a, delete /* c */
a.b, a[/* c */
b], `${/* c */
a}`];
x = [/* c */
a, b];
switch (a) { case /* c */
b: c(); }
for (/* c */
a;;) {}
export default /* c */
a;

// Behind a `(`, or a `,` for a cast
new CssDependency(/** @type {Dependency} */
dependency, /** @type {Dependency} */
dependency.context, count, dependency.sourceMap, dependency.media);

// Several on the line, and one of several lines
x = /* c */ /* d */
a;
const value = /**
 * @type {Foo}
 */
(bar.baz);

// Nothing else reads the break: a template's start, a blank line between arguments, a `return`'s parens
foo(/* c */
`foo
bar`);
x = () => /* c */
`foo
bar`;
f(a, (/* c */

b));
function g() { return (/* c */

1); }

// Kept behind a `{`, whose content starts a line
function g() { /* c */
  a();
}
x = { /* c */
  a, b };

// Kept before a comment that starts its line
x = /* c */
// d
a;

// Kept at the end of what is before it, not between a token and its operand
a() /* c */
  .bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb() /* d */
  .cccccccccccccccccccccccccccccccccccccc();
switch (a) {
  case 1: /* c */
    b();
  case(2): /* c */
    b();
  default : /* c */
    b();
}
const is = 1, y = is /* oxfmt-ignore */
foo(   a );
// Nor behind what may end its statement there
function* h() { yield /* c */
a; }
x = a++ /* c */
b;
