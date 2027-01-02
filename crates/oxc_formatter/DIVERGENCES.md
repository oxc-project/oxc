# Known divergences

Admission reasons and rules: see `crates/oxc_formatter_core/FORMATTER_POLICY.md` "Known divergences".

## array-hole-comments

- Why: invariant
- Pin: `tests/fixtures/js/comments/array-holes.js`
- Conformance:
  - `externals/prettier/js/array-exprssion/numbers-with-holes.js`

```js
// input
const a = [1, , /* c */];
[parser, /* c */, optional] = x;
const b = [
  1,
  // c
  ,
  2,
];

// ours
const a = [1, , /* c */];
[parser, /* c */, optional] = x;
const b = [
  1,
  // c
  ,
  2,
];

// prettier
const a = [1 /* c */, ,];
[parser /* c */, , optional] = x;
const b = [
  1,
  ,
  // c
  2,
];
```

A hole has no node, so Prettier's attachment relocates a comment next to it across the commas (user content, they keep the hole count) to a real element;
an own-line one then no longer has the hole's `,` starting the line after it (a `-next-line` target lost);
we keep every comment on its source side of each hole's `,`, in array expressions and array patterns alike.
Spacing follows the `,` like any separator: a comment before it is glued to it (`/* c */,`, as in `a /* c */,`),
a comment after it is spaced (`, /* c */`, as in `a, /* c */ b`), also after the last hole where Prettier glues it (`, ,/* c */`).

## type-alias-trailing-comment-move

- Why: uniform-rule (same construct, same output: exported type alias)
- Pin: `tests/fixtures/ts/semicolons/trailing-comments.ts`
- Conformance:
  - `externals/prettier/typescript/intersection/consistent-with-flow/intersection-parens.ts`
  - `externals/prettier/typescript/intersection/intersection-parens.ts`
  - `externals/prettier/typescript/union/union-parens.ts` (`type Aa3`)

```ts
// input
export type T = string /* c */;
type U = string /* c */;

// ours
export type T = string; /* c */
type U = string; /* c */

// prettier
export type T = string; /* c */
type U = string /* c */;
```

Prettier's attachment moves the comment behind the `;` only in the exported form; one uniform move-behind-the-terminator rule instead of emulating the asymmetry.

## paren-trailing-comment-operand-chain

- Why: uniform-rule (same construct, same output: return / call / assign / arrow paren sites)
- Pin: `tests/fixtures/js/comments/unary-argument-parens.js`

```js
// input
!(
  a &&
  b // B
);

// ours
!(
  a && b // B
);

// prettier
!(
  a &&
  b // B
);
```

A trailing comment before a closing paren never breaks the operand chain, as both formatters already do in every other paren-surviving position (return/throw argument, call argument, assignment, arrow body).
Prettier preserves the source break only in the unary position and only when the last operand was alone on its source line (attachment binds the comment to that operand): internal inconsistency plus source-layout sensitivity, overridden by the uniform rule.
Conditions are a separate shared rule (logical operands always break).

## operator-position-comment-double-space

- Why: uniform-rule (comment presence never changes layout)
- Pin: `tests/fixtures/js/operator-position/comments.js`
- Conformance:
  - `externals/prettier/js/binary-expression/mutiple-comments/17192.js`

`experimentalOperatorPosition: "start"`, binary-like chains: a single space before the previous operand's flushed trailing line comment.

```js
// input
y = aaaaaaaaaaaaaaaaaaaaaa && bbbbbbbbbbbbbbbbbbbbbbbb && // same line
// own line comment
cccccccccccccccccccccccccc;

// ours
y =
  aaaaaaaaaaaaaaaaaaaaaa
  && bbbbbbbbbbbbbbbbbbbbbbbb // same line
  // own line comment
  && cccccccccccccccccccccccccc;

// prettier ("bbbb  //": two spaces)
y =
  aaaaaaaaaaaaaaaaaaaaaa
  && bbbbbbbbbbbbbbbbbbbbbbbb  // same line
  // own line comment
  && cccccccccccccccccccccccccc;
```

An artifact of Prettier's comment-extraction doc surgery: an unconditional separator space that its end-of-line trimming can only remove when no line-suffix comment flushes behind it.
Same rule as CSS `comment-preceded-map-indent`: the comment stays, the tokens around it keep their comment-free layout.

## operator-position-intersection-own-line-comment

- Why: invariant
- Pin: `tests/fixtures/ts/operator-position/intersection.ts`

`experimentalOperatorPosition: "start"`, intersection types: a leading own-line comment stays own-line, above the leading `&`.

```ts
// input
type WithComment = SerializedProps &
  // own line comment
  { cause: unknown };

// ours
type WithComment = SerializedProps
  // own line comment
  & { cause: unknown };

// prettier
type WithComment = SerializedProps
  & // own line comment
  { cause: unknown };
```

Prettier's output is not a fixpoint (the second pass inlines the type with the comment behind `;`); its first pass moves the comment behind `& `, which only changes its line.
The `&` that ours starts the line after the comment with is the one the option moves to the line start, followed by the same `{`.
Binary-like chains hoist the comment in both formatters; "comment position kept" (FORMATTER_POLICY, best effort) over Prettier's internal inconsistency.

## union-suppression-whole

- Why: uniform-rule (same construct, same output: any other node after the same suppression comment, see #eol-suppression-after-assign-colon)
- Pin: `tests/fixtures/ts/union/suppression.ts`
- Conformance:
  - `externals/prettier/typescript/prettier-ignore/mapped-types.ts`
  - `externals/prettier/typescript/union/comments/18379.ts`
  - `externals/prettier/typescript/union/consistent-with-flow/prettier-ignore.ts`

A suppression comment before a union covers the whole union, wherever it sits: own-line, on the operator's line, or inline.
One after a `|` covers that member (both formatters).

```ts
// input (= ours)
type A =
  // prettier-ignore
  | Aaaa<X,Y>
  | Bbbb<X,Y>;
type B = // prettier-ignore
  | Aaaa<X,Y>
  | Bbbb<X,Y>;

// prettier
type A =
  // prettier-ignore
  Aaaa<X,Y> | Bbbb<X, Y>;
type B =
  // prettier-ignore
  Aaaa<X,Y> | Bbbb<X, Y>;
```

Prettier's `handleUnionTypeComments` retargets an own-line comment to the first member (attachment time), a hand-aligned union loses its layout.
After `type =` its printer own-lines an operator-line comment too, so the second pass retargets it (the first pass keeps the whole union);
after `let :` the whole union stays, printed from column 0 (ours indents it, #type-own-line-comment);
after `as` / `satisfies` the comment relocates behind the statement and the target is lost (#binary-cast-own-line-comment).

The last member's trailing comment ends the union too, and the outermost node ending there claims it (the rule every node follows);
Prettier gives it to the member and re-lays out the rest.

```ts
// input
type T = (
  | Aaaa<X,Y>
  | Bbbb<X,Y> // prettier-ignore
) & C;

// ours (the verbatim range starts at the union's `|`)
type T = (| Aaaa<X,Y>
  | Bbbb<X,Y> // prettier-ignore
) &
  C;

// prettier
type T = (
  | Aaaa<X, Y>
  | Bbbb<X,Y> // prettier-ignore
) & C;
```

## union-added-paren-comment-side

- Why: uniform-rule (same construct, same output: array / indexed-access types)
- Pin: `tests/fixtures/ts/union/paren-comments.ts`

```ts
// input
type KO = keyof /* c */ (A | B);

// ours
type KO = keyof /* c */ (A | B);

// prettier
type KO = keyof (/* c */ A | B);
```

Inline comments around a union's formatter-added `(` keep their source side.
Prettier moves the comment inside for `keyof`/type-operator operands while keeping it outside in array/indexed-access positions.

## eol-comment-after-assign-colon

- Why: uniform-rule (comment position kept; prettier/prettier#14617)
- Pin: `tests/fixtures/js/comments/assignment-eol-line-comment.js`, `tests/fixtures/ts/comments/operator-eol-line-comment.ts`
- Conformance:
  - `externals/prettier/js/assignment-expression/comments/string.js`
  - `externals/prettier/js/comments/array-and-object.js`
  - `externals/prettier/js/comments/assignment/variable-declarator.js`
  - `externals/prettier/js/comments/variable-declarator.js`
  - `externals/prettier/js/logical-expression/multiple-comments/17192.js`
  - `externals/prettier/typescript/comments/type-literals.ts`
  - `externals/prettier/typescript/intersection/consistent-with-flow/single-member.ts`
  - `externals/prettier/typescript/property-signature/consistent-with-flow/union.ts`
  - `externals/prettier/typescript/union/5849.ts`
  - `externals/prettier/typescript/union/comments/18106.ts`
  - `externals/prettier/typescript/union/consistent-with-flow/comment.ts`
  - `externals/prettier/typescript/union/consistent-with-flow/leading-comments.ts`

Prettier moves the comment past the value and its `;`, or onto a line of its own; ours keeps its position.
An end-of-line line comment right after `=`/`:` keeps its position (`= // c` + mandatory break).
Block comments glued after the operator before it stay there, in order; Prettier prints the line comment first and the block on the value's line, crossing the block.
A line comment before the operator rides its `line_suffix` past the operator and gets the same break; Prettier flushes it past the value.
A single-line block comment ending the left side's line trails the left side; Prettier moves it across the operator.
Comments the left side defers (own-line, or a multiline block ending its line) lead the value, the line comment follows them in source order, as Prettier prints type aliases; for JS values, Prettier prints the line comment before them.

```ts
// input
const v1 = // c
  1;
const v2 = /* c */ // d
  1;
const v3 // c
  = 1;
const v4 /* c */
  = 1;
const v5 = // c
  { a: 1 };
type Alias = // c
  "VALUE";

// ours
const v1 = // c
  1;
const v2 = /* c */ // d
  1;
const v3 = // c
  1;
const v4 /* c */ = 1;
const v5 = // c
  { a: 1 };
type Alias = // c
  "VALUE";

// prettier
const v1 = 1; // c
const v2 = // d
  /* c */ 1;
const v3 = 1; // c
const v4 = /* c */ 1;
const v5 =
  // c
  { a: 1 };
type Alias =
  // c
  "VALUE";
```

Prettier treats the same shape differently:

- JS keeps it only when the right-hand side breaks and flushes it past a fitting one (the prettier/prettier#14617-family attachment artifact),
  except an object, array or template value, which gets it own-lined (`handleAssignmentLikeComments`)
- TS type aliases and union-valued property signatures get it own-lined (the 3.9 union rewrite)
- simple-typed property signatures get it flushed past the member and its `;` separator

A default value and an enum member's follow the same rule (#default-value-comment).
So does one behind a `||`, `&&` or `??` before an object or an array (`a || // c` + break + `{ b: 1 }`), as before any other operand:
Prettier flushes it behind the `{` (`a || { // c`), where its second pass takes it for the first property's.

## eol-suppression-after-assign-colon

- Why: invariant
- Pin: `tests/fixtures/ts/ignore/eol-after-operator.ts`

Prettier's output loses the suppression's target: the right-hand side is reformatted.
A suppression line comment ending the `=` / `:` line keeps its line (#eol-comment-after-assign-colon) and still suppresses the right-hand side.

```ts
// input
const c = // prettier-ignore
  foo( a,b );

// ours
const c = // prettier-ignore
  foo( a,b );

// prettier
const c = // prettier-ignore
  foo(a, b);
```

Prettier attaches the comment as the left side's trailing comment for variable declarators and class properties (the marker then targets the name),
and as the value's leading comment for object properties and type aliases (own-lined there), so the same shape is suppressed at two of the four sites.
A type annotation before the operator (`let d: Foo = // prettier-ignore`) is not the target either way;
Prettier keeps it verbatim too (its trailing attachment), we format it.

## default-value-comment

- Why: uniform-rule (the `=` of an assignment)
- Pin: `tests/fixtures/js/comments/default-value-comment.js`, `tests/fixtures/ts/comments/enum-initializer-comment.ts`
- Conformance:
  - `externals/prettier/js/assignment-expression/comments/function.js`
  - `externals/prettier/js/comments/assignment-pattern.js`

```js
// input
function f(a = (
  /* @__PURE__ */
  g()), b = // c
  d) {}

// ours
function f(
  a =
    /* @__PURE__ */
    g(),
  b = // c
    d,
) {}

// prettier
function f(
  /* @__PURE__ */
  a = g(),
  b = d, // c
) {}
```

A comment behind the `=` of a default value or an enum member stays there, laid out as behind an assignment's `=`.
Prettier moves it to the left side: a pure annotation, a JSDoc cast or a suppression loses its target,
and a comment behind the name (`a /* c */ =`) changes places with it.

## jsx-closing-tag-line-comment

- Why: semantics
- Pin: `tests/fixtures/js/jsx/name-comment.jsx`
- Conformance:
  - `externals/prettier/jsx/comments/in-end-tag.js`

```jsx
// input
x = <a><b></b // c
> d</a>;

// ours
x = (
  <a>
    <b></b // c
    >{" "}
    d
  </a>
);

// prettier
x = (
  <a>
    <b></b> d // c
  </a>
);
```

A line comment in a closing tag stays before its `>`: behind it, it is text of the parent element.

## jsx-spread-suppression

- Why: invariant
- Pin: `tests/fixtures/js/jsx/spread-suppression.jsx`
- Conformance:
  - `externals/prettier/jsx/ignore/spread.js`

```jsx
// input
x = <div {.../* prettier-ignore */ a   +b} />;
x = <div {...(/* prettier-ignore */ a   +b).c} />;

// ours
x = <div {...(/* prettier-ignore */ a   +b)} />;
x = <div {...(/* prettier-ignore */ a   +b).c} />;

// prettier
x = <div {/* prettier-ignore */ ...(a   +b)} />;
x = <div {.../* prettier-ignore */ (a   +b).c} />;
```

A suppression stays behind the `...`, right before what it targets, as a JSDoc cast and a pure annotation do.
Prettier moves it before the `...` or out of the parens, where its target is another node on the second pass.

## line-comments-apart

- Why: invariant
- Pin: `tests/fixtures/js/comments/line-comments-apart.js`

```js
// input
x = (b // inner
); // outer

// ours
x = b; // inner
// outer

// prettier
x = b; // inner // outer
```

A comment does not join the line comment that ends up before it on the line: the two would be one comment.

## union-leading-pipe-comment-normalization

- Why: invariant
- Pin: `tests/fixtures/ts/union/leading-pipe-comments.ts`
- Conformance:
  - `externals/prettier/typescript/union/consistent-with-flow/leading-comments.ts`
  - `externals/prettier/typescript/union/consistent-with-flow/single-type.ts`

A union's leading comments normalize to behind the leading `|` (`| /* c */ A`), regardless of the source shape,
but where a line comment, one alone on its line or one behind the `=` of an alias ends its line (FORMATTER_POLICY.md E6):
ours prints every source shape as Prettier prints an un-parenthesized union (same construct, same output).
The `Why` is (2) because Prettier's output for a nested single-member paren source is not a fixpoint (its second pass prints `| /* c */ A`).

```ts
// input
type NestedParens = | (
  /* c */ | (
    | A
    // force break
    | AmemberLongEnoughToMakeTheUnionTypeBreakIntoMultipleLines
  )
);

// ours
type NestedParens =
  | /* c */ A
  // force break
  | AmemberLongEnoughToMakeTheUnionTypeBreakIntoMultipleLines;

// prettier (comment kept before the `|`)
type NestedParens =
  /* c */ | A
  // force break
  | AmemberLongEnoughToMakeTheUnionTypeBreakIntoMultipleLines;
```

Prettier does the same normalization except for nested single-member paren sources and multiline block comments starting their line, where it keeps `/* c */ | A` — an output it then reformats into `| /* c */ A` itself for the first shape (not a fixpoint); we normalize directly.

## union-hug-comment-before-dropped-paren

- Why: invariant
- Pin: `tests/fixtures/ts/union/hug-comment-dropped-paren.ts`

A single-line block comment before a hugged union's dropped `(` stops the hug on the first pass; the pin's output is not a fixpoint (idempotency).

```ts
// input
type Alias = /* c */ ({ a: string; b: number } | null);

// ours (broken)
type Alias =
  | /* c */ {
      a: string;
      b: number;
    }
  | null;

// prettier (first pass; its second pass produces ours)
type Alias = /* c */ {
  a: string;
  b: number;
} | null;
```

Kept parentheses (`keyof (...)`, `(...)[]`) keep the comment outside and the hug, in both.

## deferred-own-line-comment-stays-own-line

- Why: invariant
- Pin: `tests/fixtures/ts/semicolons/trailing-comments.ts`
- Conformance:
  - `externals/prettier/js/for-statement/continue-and-break-comment-without-blocks.js`

An own-line comment deferred across a statement terminator (printed behind the previous node) stays own-line, with its blank lines preserved; the already-printed `;` is transparent to the break measurement (`lines_after_skipping_terminators`):

```ts
// input
bar = 2
/* own line */;

quux();

// ours
bar = 2;
/* own line */

quux();

// prettier (comment glued onto the next statement, the blank hoisted above it)
bar = 2;

/* own line */ quux();
```

Prettier attaches the comment as the next statement's leading and measures its break from the source `;`, gluing them (code is glued after an own-line comment, which moves a `-next-line` directive's target); ours keeps the comment own-line and its distance to both neighbors as written.

## paren-comment-fixpoint

- Why: invariant (prettier/prettier#19893, prettier/prettier#19894, prettier/prettier#19930, prettier/prettier#19956)
- Pin: `tests/fixtures/ts/semicolons/trailing-comments-parens.ts`, `tests/fixtures/ts/semicolons/trailing-comments-class-members.ts`, `tests/fixtures/js/sequence-expression/leading-comment-in-first-element-parens.js`, `tests/fixtures/js/conditional/alternate-paren-comment.js`, `tests/fixtures/ts/conditional-type/alternate-paren-comment.ts`, `tests/fixtures/js/comments/right-edge-paren-comment.js`, `tests/fixtures/js/jsx/container-right-edge-paren-comment.jsx`, `tests/fixtures/js/comments/logical.js`, `tests/fixtures/js/comments/kept-paren-comment.js`, `tests/fixtures/js/jsx/arrow-body-paren-comment.jsx`

Comment placements in and around expression parentheses that print a fixpoint where the pin's output is not one:

```jsx
// input
x = (a & (b | c /* c */)) !== 1;
function f(o) {
  return (new_buf(0) /* c */);
}
function g() {
  return (a && b /* c */);
}
h = (a) => (<div /> /* c */);
x = (a & (b | c // c
)) !== 1;

// ours
x = (a & (b | c /* c */)) !== 1;
function f(o) {
  return new_buf(0); /* c */
}
function g() {
  return a && b; /* c */
}
h = (a) => <div />; /* c */
x =
  (a &
    (
      b | c // c
    )) !==
  1;

// prettier (first pass; its second pass moves each one again)
x = (a & (b | c) /* c */) !== 1;
function f(o) {
  return new_buf(0) /* c */;
}
function g() {
  return a && b /* c */;
}
h = (a) => <div /> /* c */;
x =
  (a &
    (b | c)) !== // c
  1;
```

- A block comment inside source parens the output keeps (`needs_parentheses`, a unary's own, a JSDoc cast) stays inside them (DIVERGENCES.md#kept-paren-comment-position);
  Prettier moves it past one `)` per pass
- A comment inside a dropped pair joins the content's trailing run, behind the `;` right before it (a `return` argument that takes no parens of the statement's: a call, an object)
- Parens re-printed only when the content breaks:
  - a binary-like `return`/`throw` argument's: the comment prints inside them when the group breaks, behind the `;` when it fits (`if_group_breaks` / `if_group_fits_on_line`)
  - a JSX element's (an arrow body, argument, initializer or right-hand side): a same-line block comment prints behind the terminator either way,
    where Prettier keeps it inside when they break
- A line comment stays inside the kept pair too, in a block, so the same group breaks on every pass
- Parens the formatter adds (no source pair) never take a comment in (`foo(x || a && b /* c */)` -> `foo(x || (a && b) /* c */)`)
- The walk to the content end goes down the right edge (assignment right-hand sides, arrow expression bodies, conditional alternates, binary and logical right operands),
  stopping at a kept source pair holding a comment
- An own-line comment in a nested conditional's dropped alternate parens is deferred to what follows, as without the parens (`a ? (b ? c : (d` + break + `// c` + break + `)) : e` -> `: // c` + break + `e`)
- A class member's same-line comment moves even when an own-line comment sits between it and the `;` (the pinned Prettier cancels the move on its first pass, then moves on its second, the `dmixed` pin); the own-line one defers to the next element, like statements
- A comment inside a sequence's parenthesized first element leads the sequence, inside the sequence's parens (DIVERGENCES.md#kept-paren-comment-position)

## kept-paren-comment-position

- Why: uniform-rule (comment position kept)
- Pin: `tests/fixtures/js/comments/kept-paren-block.js`, `tests/fixtures/js/comments/parenthesized-trailing-comment.js`, `tests/fixtures/js/comments/kept-paren-comment.js`, `tests/fixtures/js/comments/left-edge-kept-paren-comment.jsx`, `tests/fixtures/ts/semicolons/trailing-comments-class-members.ts`
- Conformance:
  - `externals/prettier/js/array-exprssion/preserve_empty_lines.js`
  - `externals/prettier/js/class-comment/superclass-2.js`
  - `externals/prettier/js/comments/15661.js`
  - `externals/prettier/js/comments/return-statement-2.js`
  - `externals/prettier/js/comments/while-like/if.js`
  - `externals/prettier/js/comments/while-like/switch.js`
  - `externals/prettier/js/comments/while-like/while.js`
  - `externals/prettier/js/nullish-coalescing/comments.js`
  - `externals/prettier/js/sequence-expression/parenthesized-trailing-comment.js`
  - `externals/prettier/js/sequence-expression/parenthesized.js`
  - `externals/prettier/js/unary-expression/comments.js`

```js
// input
(a, b, c /* c */);
x = (/* c */ a ? b : c) || d;
callee((a, b /* c */));
x = a & (b | c /* c */);
!((x = y /* c */));
class A {
  f = (g = 6 /* c */);
}
arrow = () => ({ a } /* c */);
y = (a || b // c
) && d;

// ours
(a, b, c /* c */);
x = (/* c */ a ? b : c) || d;
callee((a, b /* c */));
x = a & (b | c /* c */);
!((x = y /* c */));
class A {
  f = (g = 6 /* c */);
}
arrow = () => ({ a } /* c */);
y =
  (
    a || b // c
  ) &&
  d;

// prettier
(a, b, c); /* c */
x = /* c */ (a ? b : c) || d;
callee((a, b) /* c */);
x = a & (b | c) /* c */;
!((x = y) /* c */);
class A {
  f = (g = 6); /* c */
}
arrow = () => ({ a }) /* c */;
y =
  (a || b) && // c
  d;
```

A comment inside source parens the output keeps stays inside them, at both ends, wherever they are.
A same-line block one stays inline; with a line or an own-line one the parens print as a block, as a unary's and a function's do.
Not with a suppression at the right end, which keeps the content as written (`(a  ||  b // prettier-ignore` + break + `).c`).
One in dropped parens inside a kept pair is in that pair too (`((// c` + break + `a) || b).c`), but for a line comment at the right end (AGENTS.md "Known issues").
Outside, a remark on the last operand passes an operator and reads as about the next one.
The parens:
a pair the node prints itself (`needs_parentheses`, through the generated `fmt`) and a unary's own.
Not the one around an object as an arrow's body, whose braces hug it: a line comment there goes past the `)`.
Prettier keeps it inside only for a sequence or assignment as a declarator initializer, a `return` argument, an arrow body or an assignment's right-hand side (prettier#19263),
and elsewhere moves it past the `)` (and the `;`), one `)` per pass where pairs nest (DIVERGENCES.md#paren-comment-fixpoint).

## unary-cast-left-edge-parens

- Why: invariant
- Pin: `tests/fixtures/js/comments/type-cast-unary-left-edge.js`

```js
// input
if (!(/** @type {D} */ (d)).ruleset) {}

// ours
if (!(/** @type {D} */ (d).ruleset)) {
}

// prettier (first pass; its second pass produces ours)
if (!/** @type {D} */ (d).ruleset) {
}
```

A comment at a unary argument's left edge (a JSDoc cast here) prints right after the operator once the parens around it drop,
so the unary wraps the argument in its own parentheses (`unary_argument_takes_comment_parens`), as Prettier does when the source has it there (`!/** @type {D} */ (d).ruleset`).
The cast still binds to `(d)` in both outputs.

## left-edge-paren-comment

- Why: invariant
- Pin: `tests/fixtures/js/comments/left-edge-paren-comment.js`, `tests/fixtures/js/semicolons/left-edge-paren-comment-asi-guard.js`, `tests/fixtures/js/comments/function-paren-comment.js`
- Conformance:
  - `externals/prettier/js/comments/return-statement.js` (the rest: AGENTS.md "Known issues")
  - `externals/prettier/js/ignore/issue-11077.js`
  - `externals/prettier/js/ignore/issue-14404.js`
  - `externals/prettier/js/ignore/semi/class-expression-decorator.js`
  - `externals/prettier/js/ignore/semi/head-ignored.js`
  - `externals/prettier/typescript/prettier-ignore/issue-14238.ts`

```js
// input
x = (/* c */ a ? b : c) && d || e;
y = (/* @__PURE__ */ a() || b).c;
z = (
  // prettier-ignore
  a   +   b).c;

// ours
x = ((/* c */ a ? b : c) && d) || e;
y = (/* @__PURE__ */ a() || b).c;
z = (
  // prettier-ignore
  a   +   b
).c;

// prettier (first pass; its second pass prints `/* c */ ((a ? b : c) && d) || e`, and formats `a + b` in `z`)
x = (/* c */ (a ? b : c) && d) || e;
y = /* @__PURE__ */ (a() || b).c;
z = // prettier-ignore
(a   +   b).c;
```

A comment in the dropped parens at an expression's left edge leads the outermost node starting there:
a second pass finds it there, as the source paren it was in is gone.
One inside source parens the output keeps stays inside them (#kept-paren-comment-position), so `x` keeps it.
An arrow body's sequence is the exception: its comments print before the parens the arrow prints (`() =>` + break + `/* c */ (a, b)`), as in Prettier,
and a conditional's too.

For a function this is more than its side: a JSDoc comment types it from inside its parens only, before the `(` tsc loses its `@param`.
Prettier keeps it inside for a function called in place, and moves it out for any other (`.call()`, an operand):

```js
// input (= ours)
x = (
  /** @param {number} a */
  (a) => a
).call(null, 1);

// prettier
x = /** @param {number} a */ ((a) => a).call(null, 1);
```

One that binds to what follows it (a pure annotation, a type cast, a suppression) stays inside the added parens:
outside, it applies to the whole of them (`a()` is no longer pure, the suppression is lost on the next pass).

## conditional-operator-own-line-comment

- Why: invariant
- Pin: `tests/fixtures/js/conditional/operator-own-line-comment.js`, `tests/fixtures/ts/conditional-type/branch-comments.ts`
- Conformance:
  - `externals/prettier/js/conditional-expression/comments.js`
  - `externals/prettier/typescript/conditional-types/comments.ts`

```js
// input
x = a
  ? b
  /* c */
  : d;

// ours
x = a
  ? b
  : /* c */
    d;

// prettier (first pass, then its second pass)
x = a
  ? b
  : /* c */
    d;
x = a ? b : /* c */ d;
```

A comment alone on its line around a conditional's `?` or `:` prints behind the operator and keeps the break after it, a line or a block one, from either side.
Prettier's first pass prints the same, then its second pass joins the branch to a block one: not a fixpoint, and a `-next-line` target is lost.
One binding to the branch joins it (`? /* @__PURE__ */ b()`).
A pure annotation or a type cast comment before the operator stays before it:
it binds to nothing there, and moved behind it would make the call pure (esbuild drops it) or a cast (`: /** @type {T} */ (c, d)`). Prettier moves both.

## operator-own-line-comment

- Why: invariant
- Pin: `tests/fixtures/js/comments/operator-own-line-comment.js`, `tests/fixtures/js/comments/declaration-keyword-comment.js`
- Conformance:
  - `externals/prettier/js/import-statement/empty-import/empty-import.js`
  - `externals/prettier/typescript/import-export/empty-import.ts`
  - `externals/prettier/typescript/union/comments/18787.ts`

```js
// input
x = [...
/* c */
a];
var
/* c */
b = 1;
import {} from
// c
"d";

// ours
x = [
  /* c */
  ...a,
];
var
  /* c */
  b = 1;
import {} from
// c
"d";

// prettier (first pass, then its second pass)
x = [
  .../* c */
  a,
];
var /* c */
  b = 1;
import {} from // c
"d";
x = [.../* c */ a];
var /* c */ b = 1;
```

A comment alone on its line behind an operator or a keyword keeps both breaks, a line and a block one alike,
and one behind a `...` goes before it, as in a JSX spread.
Prettier moves it to the operator's line, then its second pass joins the next line to a block one: not a fixpoint, and a target read by line (`-next-line`, `/* c8 ignore next */`) is lost.

## type-own-line-comment

- Why: invariant
- Pin: `tests/fixtures/ts/comments/type-own-line-comment.ts`
- Conformance:
  - `externals/prettier/typescript/comments/consistent-with-flow/19903.ts`
  - `externals/prettier/typescript/import-type/long-module-name/long-module-name4.ts`
  - `externals/prettier/typescript/keyword-types/keyword-types-with-parens-comments.ts`
  - `externals/prettier/typescript/prettier-ignore/mapped-types.ts`
  - `externals/prettier/typescript/property-signature/consistent-with-flow/intersection.ts`

```ts
// input
import a =
// c
b.c;
type T<
  U extends
  // d
  A> = U;
let e: // f
G;

// ours
import a =
  // c
  b.c;
type T<
  U extends
    // d
    A,
> = U;
let e: // f
  G;

// prettier (first pass, then its second pass)
import a = // c
b.c;
type T<
  U extends // d
  A,
> = U;
import a = b.c; // c
type T<
  U extends // d
    A,
> = U;
let e: // f
G;
```

A comment alone on its line inside a type, or before a type annotation's `:`, keeps its line.
Behind an operator or a keyword (`:`, `=>`, `is`, `keyof`, `extends`) it is indented with what follows, as behind an assignment's `=`,
and so is the type behind a comment ending the operator's line, which Prettier prints at the column of the statement.
Around the `.` of a name (`A.B`) it stays before the `.`, as in a member expression.
Prettier moves it to the end of the line before, where its second pass takes it for a trailing comment: not a fixpoint, and a `-next-line` target is lost.

## require-define-argument-comment

- Why: uniform-rule (same construct, same output: `it("a", () => {}` + `// c` + break + `)`)
- Pin: `tests/fixtures/js/arguments/require-comments.js`

```js
// input
define(["a"], function () {} // c
);

// ours
define(
  ["a"],
  function () {}, // c
);

// prettier
define(["a"], function () {}); // c
```

`require` and `define` join their arguments on one line, as a test call does.
Like for a test call, a comment around the arguments turns that layout off, so it stays in the call.
Prettier does so for a test call and right after the first argument of `require` only.

## export-namespace-comment

- Why: uniform-rule (same construct, same output: `import /* c */ * as a`)
- Pin: `tests/fixtures/js/comments/export-all-as.js`

```ts
// input
export /* c */ * as a from "a";

// ours
export /* c */ * as a from "a";

// prettier
export * as /* c */ a from "a";
```

Prettier moves the comment past the `*` in a `.ts` file only: it keeps it in a `.js` one, and for an import in both.

## statement-body-comment-before-semicolon

- Why: invariant
- Pin: `tests/fixtures/js/semicolons/statement-body-comment-before-semicolon.js`

```js
// input
if (a) b() // c
; else d()

// ours
if (a) b(); // c
else d();

// prettier (first pass; its second pass produces ours)
if (a)
  b(); // c
else d();
```

A line comment between a body and its `;` on a later line prints behind the `;`,
where the next pass reads it as the whole statement's: it does not break the body onto its own line,
except a `do`'s, whose `while` has to start a line then (as in Prettier).

## conditional-type-extends-comments

- Why: invariant
- Pin: `tests/fixtures/ts/conditional-type/extends-comments.ts`, `tests/fixtures/ts/union/suppression.ts`

```ts
// input
type T<U> = U extends // a
// b
X ? I : never;
type S<U> = U extends // a
X ? I : never;

// ours
type T<U> = U extends // a
    // b
    X
  ? I
  : never;
type S<U> = U extends // a
    X
  ? I
  : never;

// prettier
type T<U> = U extends // b // a
X
  ? I
  : never;
type S<U> = U extends X // a
  ? I
  : never;
```

The comments after a conditional type's `extends` lead the extends type, in order, each keeping its line, indented past the `?`, like after the `extends` of an interface or a class;
those before the keyword trail the check type, but a line comment, which goes behind the keyword: no break may come before it.
Prettier attaches a comment ending the `extends` line to the check type, so it rides past the extends type's own-line comments: merged into one line and reordered (alters a comment).
A suppression comment there targets the extends type, as after an `=`.

## binary-cast-own-line-comment

- Why: invariant (prettier/prettier#19939, prettier/prettier#19958)
- Pin: `tests/fixtures/ts/comments/binary-cast-own-line-comment.ts`
- Conformance:
  - `externals/prettier/typescript/as/as-const/as-const.ts`
  - `externals/prettier/typescript/as/comments/18160.ts`

Prettier's output moves an own-line comment before `as const` past `const` and the `;`, so `const` no longer starts the line after it (a `-next-line` target lost); its other moves are end-of-line comments crossing the type and the `;`.
Comments around the operator keep their source side and their line-start side — the head-body comment policy applied to the operator gap, unifying it with `=`/`:` (`eol-comment-after-assign-colon`) and statement head-body gaps:

- before the operator: trail the expression, never cross the operator — except what the grammar-defined slot cannot hold (no line terminator may precede the operator, a multiline comment's interior counts): those normalize to the type side so the output re-parses
- glued after the operator: stay on the operator's line; a line comment forces the type onto the next line, a block comment leaves the layout free to inline the type
- own-line: lead the type on its own line, the type breaks under the operator

```ts
// input
const eolLine = 1 as // c
Foo;
const eolBlock = {} satisfies /* c */
{};
const asConst = 1 as
// c
const;

// ours
const eolLine = 1 as // c
  Foo;
const eolBlock = {} satisfies /* c */ {};
const asConst = 1 as
  // c
  const;

// prettier: relocates the line comment across the type and the `;`,
// and the block comment backward across the operator
const eolLine = 1 as Foo; // c
const eolBlock = {} /* c */ satisfies {};
const asConst = 1 as const;
// c
```

Prettier is converging on its own piecewise fixes: an own-line comment leads the type on its own line since prettier/prettier#19939, as ours; endOfLine comments are still relocated (prettier/prettier#19958 would normalize them toward own-line); we preserve the written position instead, so the entry outlives them.

`as const` follows the same policy (`const` is a type like any other; the pinned Prettier relocates its comments across `const` and the `;`).
A union type claims the after-operator comments as its leading comments and places them itself (own-line and line comments lead the members, inline blocks go behind the `|`, see #union-leading-pipe-comment-normalization), the same placement as after a type alias's `=`; the glued line comment keeps the operator's line either way (`1 as // c` + break, where the pinned Prettier relocates it across the type and the `;`).

## head-body-comment-relocation

- Why: invariant (prettier/prettier#19894, prettier/prettier#12880, prettier/prettier#7745, prettier/prettier#5900)
- Pin: see the per-shape list below
- Conformance:
  - `externals/prettier/js/arrow-function/issue-17421.js`
  - `externals/prettier/js/class-comment/misc.js`
  - `externals/prettier/js/class-comment/superclass.js`
  - `externals/prettier/js/comments/between-head-and-body/between-head-and-body.js`
  - `externals/prettier/js/comments/between-head-and-body/empty-statement.js`
  - `externals/prettier/js/comments/dangling_for.js`
  - `externals/prettier/js/comments/function-declaration.js`
  - `externals/prettier/js/comments/function/18146.js`
  - `externals/prettier/js/comments/function/between-parentheses-and-function-body.js`
  - `externals/prettier/js/comments/try.js`
  - `externals/prettier/js/explicit-resource-management/valid-await-using-comments.js`
  - `externals/prettier/js/for-of-statement/comments.js`
  - `externals/prettier/js/for-statement/9812-2.js`
  - `externals/prettier/js/if-statement/expr_and_same_line_comments.js`
  - `externals/prettier/js/if-statement/issue-15168.js`
  - `externals/prettier/js/if-statement/non-block.js`
  - `externals/prettier/js/import-assertions/empty.js` (an import's `with`)
  - `externals/prettier/js/import-assertions/keyword-detect.js` (an import's `with`)
  - `externals/prettier/js/import-attributes/empty.js` (an import's `with`)
  - `externals/prettier/js/import-attributes/keyword-detect.js` (an import's `with`)
  - `externals/prettier/js/label/comment.js`
  - `externals/prettier/js/switch/comments.js`
  - `externals/prettier/js/trailing-comma/trailing_whitespace.js`
  - `externals/prettier/js/try-statement/try.js`
  - `externals/prettier/typescript/class-comment/class-implements.ts` (the rest: AGENTS.md "Known issues")
  - `externals/prettier/typescript/class-comment/declare.ts` (the rest: AGENTS.md "Known issues")
  - `externals/prettier/typescript/comments/before-body/before-body.ts`
  - `externals/prettier/typescript/interface/comments-generic.ts`
  - `externals/prettier/typescript/interface2/comments-declare.ts`
  - `externals/prettier/typescript/interface2/comments.ts`

The head-body comment policy family (see AGENTS.md "Head-body and operator gaps (class 3)"): comments between a head and its body keep their position, where Prettier's attachment relocates them across the delimiters (a body's braces, a head's parens), user content.
The invariant: an own-line comment pulled inside braces or parens, or hoisted above a label, no longer has the code after it starting its next line (a `-next-line` target lost), and the for-in/for-of head is not a fixpoint.

```js
// input
function f() // c
{
  g();
}

// ours
function f() // c
{
  g();
}

// prettier
function f() {
  // c
  g();
}
```

The shapes, each pinned by its fixture:

- Line and own-line comments before a body's `{` stay outside the braces; Prettier pulls them inside (function/arrow/method/class/try/catch/finally/interface/switch clauses), past the braces entirely (enum/namespace/module), into the catch parameter's parens, or hoists a labeled statement's comment above the label
  - The same for a `switch`: Prettier moves a comment behind its `)`, or right behind its `{`, into the parens
  - `tests/fixtures/js/comments/head-body-blocks.js`, `tests/fixtures/js/comments/try-catch-finally-head.js`, `tests/fixtures/ts/comments/declaration-head-body.ts`, `tests/fixtures/ts/comments/method.ts`, `tests/fixtures/js/switch/clause-block-comment.js`
- The same before an empty-statement body's `;`; Prettier pulls the comment backward inside the head's parens (`while (x /* c */);`) or hoists an own-line one onto the head line
  - `tests/fixtures/js/comments/empty-statement-head.js`
- Comments in a classic for-head keep their slot between the `;`s; Prettier moves empty-slot comments backward across the `;`s onto the init, or forward out of the parens entirely when every slot is empty (`for (/*c*/;;)` -> `for (;;) /*c*/`)
  - Ours moves one before the `(` into the first slot
  - `tests/fixtures/js/comments/for-head-slots.js`
- Comments between a `}` and a following `else`/`catch`/`finally`/`while` keep their side of the keyword; Prettier pulls them into the next block (or past a do-while's whole `while (x);` head)
  - `tests/fixtures/js/comments/try-catch-finally-head.js`, `tests/fixtures/js/comments/do-while-head.js`
- Comments around a module's `with` (`assert`) keep their side of the keyword, and one in its empty `{}` stays inside;
  Prettier moves them before the keyword (`"m" /* c */ with {}`), a line comment past the statement's `;`
  - `tests/fixtures/js/import-attributes/keyword-comments.js`, `tests/fixtures/ts/comments/declaration-head-body.ts`
- Comments around the `in` / `of` of a for-in/for-of head keep their side and their line. One on a line of its own, or ending the line behind the keyword, breaks the head at its parens
  - `tests/fixtures/js/comments/for-in-of-operator.js`
- A line comment behind the right side of a for-in/for-of head stays before the `)` (the head flushes it); Prettier moves it past the body's `{` and is not a fixpoint there (prettier/prettier#12880)
  - `tests/fixtures/js/comments/head-paren-line-comment.js`
- A blank line between an own-line comment and a following `else` is preserved like any other leading position; Prettier collapses it
  - `tests/fixtures/ts/comments/if.ts`
- An `if` consequent's trailing line comment rides the line; Prettier's attachment marks the consequent multiline and breaks it onto its own line — only with an `else`: every sibling shape (plain statement, no-`else` `if`, `while`/`for` bodies) stays inline in both formatters (but for a suppression, AGENTS.md "Known issues")
  - `tests/fixtures/js/comments/head-body-blocks.js`
- A multiline block comment before the `{` stays inline like any same-line block comment; Prettier own-lines it for while/do/else heads, and for if/for-in/for-of/with heads where it ends its line (#mid-line-block-comment), keeping it inline everywhere else
  - `tests/fixtures/js/comments/multiline-block-head.js`

## union-annotation-flat-retry

- Why: style-hold (oxc#25841)
- Pin: `tests/fixtures/ts/union/annotation-flat-retry.ts`, `tests/fixtures/ts/union/alias-flat-retry.ts`
- Conformance:
  - `externals/appwrite-console/cardGrid.svelte`
  - `externals/appwrite-console/drop.svelte`
  - `externals/appwrite-console/estimatedCard.svelte`
  - `externals/astrowind/components/common/Metadata.astro`
  - `externals/astrowind/pages/[...blog]/index.astro`
  - `externals/ng-zorro-antd/components/button/button.component.ts`
  - `externals/ng-zorro-antd/components/cdk/overflow/overflow-container.component.ts`
  - `externals/ng-zorro-antd/components/date-picker/date-picker.component.ts`
  - `externals/ng-zorro-antd/components/date-picker/date-range-popup.component.ts`
  - `externals/ng-zorro-antd/components/date-picker/inner-popup.component.ts`
  - `externals/ng-zorro-antd/components/drawer/drawer.component.ts`
  - `externals/ng-zorro-antd/components/dropdown/dropdown-menu.component.ts`
  - `externals/ng-zorro-antd/components/empty/embed-empty.component.ts`
  - `externals/ng-zorro-antd/components/empty/empty.component.ts`
  - `externals/ng-zorro-antd/components/form/form-control.component.ts`
  - `externals/ng-zorro-antd/components/form/form-item.component.ts`
  - `externals/ng-zorro-antd/components/modal/modal.component.ts`
  - `externals/ng-zorro-antd/components/resizable/resize-handle.component.ts`
  - `externals/ng-zorro-antd/components/slider/handle.component.ts`
  - `externals/ng-zorro-antd/components/slider/slider.component.ts`
  - `externals/ng-zorro-antd/components/steps/steps.component.ts`
  - `externals/ng-zorro-antd/components/tabs/tab-body.component.ts`
  - `externals/ng-zorro-antd/components/time-picker/time-picker-panel.component.ts`
  - `externals/ng-zorro-antd/components/tree-select/tree-select.component.ts`
  - `externals/ng-zorro-antd/components/upload/upload.component.ts`
  - `externals/prettier/typescript/as/as.ts`
  - `externals/prettier/typescript/as/break-after-keyword/18148.ts`
  - `externals/prettier/typescript/conformance/types/union/unionTypeCallSignatures.ts`
  - `externals/prettier/typescript/conformance/types/union/unionTypeConstructSignatures.ts`
  - `externals/prettier/typescript/conformance/types/union/unionTypeIndexSignature.ts`
  - `externals/prettier/typescript/type-parameters-arguments/constraints-and-default.ts`
  - `externals/prettier/typescript/union/consistent-with-flow/81-characters.ts`
  - `externals/prettier/typescript/union/union-parens.ts` (the `as (string | undefined)[]` cast)
  - `externals/vue-vben-admin/@core/ui-kit/shadcn-ui/src/components/render-content/render-content.vue`
  - `externals/vue-vben-admin/effects/common-ui/src/components/api-component/api-component.vue`
  - `externals/webawesome/badge/badge.ts`
  - `externals/webawesome/button/button.ts`
  - `externals/webawesome/callout/callout.ts`
  - `externals/webawesome/checkbox/checkbox.ts`
  - `externals/webawesome/color-picker/color-picker.ts`
  - `externals/webawesome/copy-button/copy-button.ts`
  - `externals/webawesome/details/details.ts`
  - `externals/webawesome/dropdown-item/dropdown-item.ts`
  - `externals/webawesome/dropdown/dropdown.ts`
  - `externals/webawesome/format-number/format-number.ts`
  - `externals/webawesome/icon/icon.ts`
  - `externals/webawesome/input/input.ts`
  - `externals/webawesome/number-input/number-input.ts`
  - `externals/webawesome/page/page.ts`
  - `externals/webawesome/popup/popup.ts`
  - `externals/webawesome/qr-code/qr-code.ts`
  - `externals/webawesome/radio-group/radio-group.ts`
  - `externals/webawesome/radio/radio.ts`
  - `externals/webawesome/rating/rating.ts`
  - `externals/webawesome/select/select.ts`
  - `externals/webawesome/slider/slider.ts`
  - `externals/webawesome/switch/switch.ts`
  - `externals/webawesome/tag/tag.ts`
  - `externals/webawesome/textarea/textarea.ts`
- Drop when: the wait-and-see on Prettier 3.9's union style resolves (follow, or re-classify)

```ts
/* input */
autoSelect?: "first" | "last" | "one" | ((item: OptionsItem[]) => OptionsItem) | false;

/* ours */
autoSelect?:
  | "first"
  | "last"
  | "one"
  | ((item: OptionsItem[]) => OptionsItem)
  | false;

/* prettier */
autoSelect?:
  "first" | "last" | "one" | ((item: OptionsItem[]) => OptionsItem) | false;
```

A union broken out of its position behind a `:`, an `as`, or a type parameter's `extends` / `=` expands to leading-`|` members right away;
Prettier 3.9 changed this to first retry the whole union FLAT on the indented next line and only then expand.
Community pushback on the 3.9 style (users migrated to Oxfmt over it) put following on hold:
ours deliberately matches Prettier 3.8's output for this construct.

The same hold at a type alias's `=`:

```ts
/* input */
type Narrow = "primary" | "danger" | "warning" | "muted" | "success" | "information";

/* ours */
type Narrow =
  | "primary"
  | "danger"
  | "warning"
  | "muted"
  | "success"
  | "information";

/* prettier */
type Narrow =
  "primary" | "danger" | "warning" | "muted" | "success" | "information";
```

A union that would hug (`X | null`) expands the same way once a member has a comment (`/* c */ X | null`).

## arrow-exact-fill-signature

- Why: uniform-rule (same construct, same output: arrow with a non-conditional body)
- Pin: `tests/fixtures/js/arrow-function/exact-fill-signature.js`
- Conformance:
  - `externals/ng-zorro-antd/components/auto-complete/autocomplete.component.ts`

```js
/* input (printWidth 80) */
const exactlyFillsThePrintWidthEightySignatureLinePaddedToLengthOkOkOkO = (x) => cond ? longlonglong : shortshort;
const exactlyFillsThePrintWidthEightySignatureLinePaddedToLength = (x) => (y) => cond ? longlonglong : shortshort;

/* ours */
const exactlyFillsThePrintWidthEightySignatureLinePaddedToLengthOkOkOkO = (x) =>
  cond ? longlonglong : shortshort;
const exactlyFillsThePrintWidthEightySignatureLinePaddedToLength = (x) => (y) =>
  cond ? longlonglong : shortshort;

/* prettier */
const exactlyFillsThePrintWidthEightySignatureLinePaddedToLengthOkOkOkO = (
  x,
) => (cond ? longlonglong : shortshort);
const exactlyFillsThePrintWidthEightySignatureLinePaddedToLength =
  (x) => (y) => (cond ? longlonglong : shortshort);
```

An arrow (single or chain) whose signature line EXACTLY fills the print width keeps it and puts the body on the next line, whatever the body.
Prettier breaks the signature only for a parens-adding conditional body:
its hug layout puts a literal space after `=>`, outside the group that may break the body onto the next line,
so the space is counted although it is trimmed whenever the body breaks.
As the last call argument, Prettier breaks all the arguments instead of hugging the arrow.
One char over and the outputs converge.

## suppressed-terminator-per-semi

- Why: uniform-rule (same construct, same output: suppressed statement; prettier/prettier#20557)
- Pin: `tests/fixtures/js/semicolons/suppressed-statement.js`, `tests/fixtures/ts/semicolons/suppressed-class-member.ts`

```ts
// input (semi: true)
// prettier-ignore
type A = 1
abstract class C {
  // prettier-ignore
  abstract m( ): void
}

// ours
// prettier-ignore
type A = 1;
abstract class C {
  // prettier-ignore
  abstract m( ): void;
}

// prettier
// prettier-ignore
type A = 1
abstract class C {
  // prettier-ignore
  abstract m( ): void
}
```

A suppression comment protects content; a terminator the formatter owns (a statement's, directive's or class member's `;`, the token-class table in AGENTS.md) follows `semi` as it does everywhere else.
Prettier does so for a statement, a directive and a class property since prettier/prettier#20557,
but prints unexported type aliases, `declare function`s, abstract methods and index signatures whole, `;` included.
Its node list is still converging on that rule, so ours takes it now for every terminator-owned node:
- the review of #20557: [“many cases not tested”](https://github.com/prettier/prettier/pull/20557#discussion_r4626459387)
- prettier/prettier#20716: no `;` after an exported function, class, interface or enum
- prettier/prettier#20719 (open): no `;` for any node without a terminator of its own; ours already matches

## suppressed-cast-comment-asi-guard

- Why: semantics (Prettier's guard placement detaches the type cast; verified with tsc)
- Pin: `tests/fixtures/js/semicolons/suppressed-cast-comment-asi-guard.js`

```js
// input (semi: false)
// prettier-ignore
/** @type {string[]} */ (cast).sort();

// ours
// prettier-ignore
;/** @type {string[]} */ (cast).sort()

// prettier
// prettier-ignore
/** @type {string[]} */ ;(cast).sort()
```

A cast comment types its parenthesized expression only when directly adjacent:
with Prettier's placement tsc reports the target as its uncast type again.

Prettier's `printIgnored` prepends the guard to the ignored slice, which starts after the leading comments;
we reuse the reprint path's split (`write_leading_comments_with_asi_guard`, called from `write_suppressed_statement`), so the guard, the cast comment, and the verbatim content print in that order.

## annotated-function-callee

- Why: semantics (verified with tsc: Prettier's parentheses turn the annotation into a cast, which checks less)
- Pin: `tests/fixtures/js/typecast/annotated-function-callee.js`

```js
// input
function build() {
  return (/** @type {Fn} */
    function f(x) { return x; }(1));
}

// ours
function build() {
  return /** @type {Fn} */ function f(x) {
    return x;
  }(1);
}

// prettier
function build() {
  return (
    /** @type {Fn} */
    (function f(x) {
      return x;
    })(1)
  );
}
```

A function called in place takes parentheses for the style only, except at the start of a statement.
Right behind a `/** @type */` with no paren they would make it a cast of the function, so none are added,
and the source's around both are dropped (`(/** @type {Fn} */ function () {})(1)`).
Prettier's second pass then breaks the new cast's parentheses: not a fixpoint.

## cast-comment-inside-added-parens

- Why: semantics (Prettier's placement rebinds the cast to the added parens; verified with tsc; prettier/prettier#19645, prettier/prettier#19652)
- Pin: `tests/fixtures/js/comments/type-cast-comment-inside-added-parens.js`, `tests/fixtures/js/comments/annotation-target.js`

```js
// input
var p = (/** @type {D} */ (a), b);

// ours
var p = (/** @type {D} */ (a), b);

// prettier
var p = /** @type {D} */ ((a), b);
```

A cast comment types the parenthesized expression directly after it.
When the comment binds to an inner expression and the formatter adds parentheses around the whole (a `??` in a conditional branch, a sequence), it prints inside the added pair so the cast keeps its target.
So does a pure annotation, which a bundler ignores before a `(` that holds more than the call,
and it goes inside where the parens are added around the start only: `x = /* @__PURE__ */ a() && b || c` -> `x = (/* @__PURE__ */ a() && b) || c`.
One on the line of the token before it joins what follows it, one on a line of its own or with a line comment behind it keeps its line: the pair prints as a block.
Printed outside, the cast covers the whole expression and tsc types the inner expression as its uncast type again.
Prettier keeps it inside for a `??` in a conditional branch since #19652, and still moves it outside a sequence.

## triple-star-jsdoc-hard-break

- Why: uniform-rule (a block comment starting with `/**` is JSDoc)
- Pin: `tests/fixtures/js/comments/jsdoc-trailing-double-space.js`

```js
// input
/***
 * a··
 * b
 */

// ours
/***
 * a··
 * b
 */

// prettier
/***
 * a
 * b
 */
```

`·` marks a trailing space.
Prettier keeps the Markdown hard break in `/**` only, following jsdoc3.
Tools disagree on `/***`: TypeScript (`isJSDocLikeText`, so editor hovers) treats it as JSDoc, jsdoc3 ignores it.
Formatting it as JSDoc does not break jsdoc3, which ignores it either way.
Type cast comments already follow the rule, in Prettier too.

## vitest-test-call

- Why: uniform-rule (same construct, same output: `it.only(name, callback)`)
- Pin: `tests/fixtures/js/calls/vitest-test-call.js`

```js
// input (printWidth: 80)
it.only("does something really long and descriptive with the formatter output", async () => {
  expect(1).toBe(1);
});
it.concurrent("does something really long and descriptive with the formatter output", async () => {
  expect(1).toBe(1);
});

// ours: both keep the compact test call layout
it.only("does something really long and descriptive with the formatter output", async () => {
  expect(1).toBe(1);
});
it.concurrent("does something really long and descriptive with the formatter output", async () => {
  expect(1).toBe(1);
});

// prettier: `it.only` keeps it, `it.concurrent` breaks the arguments
it.only("does something really long and descriptive with the formatter output", async () => {
  expect(1).toBe(1);
});
it.concurrent(
  "does something really long and descriptive with the formatter output",
  async () => {
    expect(1).toBe(1);
  },
);
```

Vitest's test calls (`.concurrent`, `.sequential`, `.fails`, `.shuffle`, `bench`) and `Deno.test` take the same `(name, callback)` arguments as `it.only`, and get its compact test call layout.
Prettier's callee list covers only the Jest / Jasmine / Playwright names, so the others print like any other call.
The full callee list is `contains_a_test_pattern` in `src/utils/call_expression.rs`.

## opener-own-line-comment

- Why: uniform-rule (comment line breaks kept)
- Pin: `tests/fixtures/js/comments/behind-opener.jsx`, `tests/fixtures/ts/enum/computed-name-comment.ts`
- Conformance:
  - `externals/prettier/jsx/comments/in-attributes.js`
  - `externals/prettier/jsx/comments/in-opening-tag-name.js`

```jsx
// input, ours
a = {
  [
    /* c */
    b
  ]: 1,
};
for (
  /* c */
  const a of b
) {
}
x = (
  <a
    b=
      /* c */
      "1"
  />
);

// prettier
a = {
  [/* c */
  b]: 1,
};
for (/* c */
const a of b) {
}
x = (
  <a b=/* c */
  "1" />
);
```

A computed key, a `for`-`in` / `for`-`of` head, a JSX tag name and an attribute's value take no line break by themselves.
A line comment right behind their opener, or a comment alone on its line there, makes them a block, as Prettier prints an array, a computed member or an `if` head;
behind an attribute's `=` only the latter does.
Joined to the opener, a `-next-line` directive loses its target.

## pure-annotation-parens

- Why: semantics (verified with the oxc parser: the outer call is marked `pure`)
- Pin: `tests/fixtures/js/comments/annotation-target.js`, `tests/fixtures/ts/comments/annotation-target.ts`

```js
// input, ours
(/* @__PURE__ */ createStore()).subscribe(render);

// prettier
/* @__PURE__ */ createStore().subscribe(render);
```

A pure annotation applies to the outermost call starting behind it.
The parens limit it to `createStore()`, without them a bundler may drop the subscription too.
They stay only where a call or a tag follows them: `(/* @__PURE__ */ a()).b` prints as `/* @__PURE__ */ a().b`.
One before a function in its own parens is for no call (`(/* @__PURE__ */ function () {})()`), and stays inside them too: outside, a bundler drops the call.

## comma-comment-side

- Why: uniform-rule (comment position kept)
- Pin: `tests/fixtures/ts/comments/behind-comma.ts`
- Conformance:
  - `externals/prettier/js/array-exprssion/numbers-with-tricky-comments.js`
  - `externals/prettier/js/destructuring-ignore/ignore.js`
  - `externals/prettier/js/object-property-ignore/ignore.js`

```js
// input
x = {
  a: 1, /* about a */
  b: 2, /* about b */
};
f(a, /* @__PURE__ */
b());

// ours
x = {
  a: 1, /* about a */
  b: 2, /* about b */
};
f(a, /* @__PURE__ */ b());

// prettier
x = {
  a: 1 /* about a */,
  b: 2 /* about b */,
};
f(a /* @__PURE__ */, b());
```

A comment ending its line behind a `,` stays behind it, whether the list breaks or not.
A type cast or a bundler annotation leads the next element, on its line: it is for that one (not with a suppression, for the element before).
Prettier moves a block comment before the `,`: an annotation leaves its target.
The comment does not break the list, as any other inline block comment.
In an array of numbers that breaks and fills the lines, the comment ends its line there too:
joined, it reads as the next number's on a second pass, which fills differently.

## annotation-comment-space

- Why: uniform-rule (same construct, same output: a parameter's and a variable's type annotation)
- Pin: `tests/fixtures/ts/comments/before-annotation.ts`
- Conformance:
  - `externals/prettier/typescript/property-signature/consistent-with-flow/comments.ts`

```ts
// input
let a /* c */: B;
type T = { a /* c */: B };

// ours
let a /* c */ : B;
type T = { a /* c */ : B };

// prettier
let a /* c */ : B;
type T = { a /* c */: B };
```

A block comment before a type annotation's `:` has a space on both sides, whatever the annotation is for.
One ending its line behind an index signature's `]` goes into the brackets, as in Prettier (`[k: string /* c */]: B`).

## argument-blank-line-before-comma

- Why: uniform-rule (same construct, same output: array elements, import specifiers, type arguments)
- Pin: `tests/fixtures/js/arguments/blank-lines.js`

```js
// input
f(a

, b);

// ours
f(a, b);

// prettier
f(
  a,

  b,
);
```

Only a blank line behind the `,` separates two arguments; Prettier moves the one before it there.

## first-argument-dangling-comment-hug

- Why: uniform-rule (comment presence never changes layout)
- Pin: `tests/fixtures/js/comments/calls/first-argument-dangling-comment.js`

```js
// input
a(function (/* c */) { c; }, b);
a(function (/* c */ x) { c; }, b);

// ours: both hug
a(function (/* c */) {
  c;
}, b);
a(function (/* c */ x) {
  c;
}, b);

// prettier: the first breaks the arguments
a(
  function (/* c */) {
    c;
  },
  b,
);
a(function (/* c */ x) {
  c;
}, b);
```

A comment in an empty parameter list, block or line, does not stop a first-argument function or arrow from hugging;
a comment before or after the function does, as in Prettier.
Prettier stops the hug for the inner comment too, but keeps it for a comment leading a parameter and for a last-argument function with the same comment.
Same rule as `DIVERGENCES.md#operator-position-comment-double-space`: the comment stays, the tokens around it keep their comment-free layout.

## new-last-argument-function-parameters

- Why: uniform-rule (same construct, same output: `a(x, function (p) {})`)
- Pin: `tests/fixtures/js/new-expression/last-argument-function-parameters.js`

```js
// input (printWidth: 80)
new A(longArgumentNumberOne.withSomeProperty.andAnother, function (cccccccccccc, dddddddddddd) {});
a(longArgumentNumberOne.withSomeProperty.andAnother, function (cccccccccccc, dddddddddddd) {});

// ours: both break the arguments
new A(
  longArgumentNumberOne.withSomeProperty.andAnother,
  function (cccccccccccc, dddddddddddd) {},
);
a(
  longArgumentNumberOne.withSomeProperty.andAnother,
  function (cccccccccccc, dddddddddddd) {},
);

// prettier: `new` hugs the function and breaks its parameters
new A(longArgumentNumberOne.withSomeProperty.andAnother, function (
  cccccccccccc,
  dddddddddddd,
) {});
a(
  longArgumentNumberOne.withSomeProperty.andAnother,
  function (cccccccccccc, dddddddddddd) {},
);
```

`new` hugs a last-argument function as a call does: where a call breaks the arguments rather than the function's parameters, `new` does too.
Prettier breaks the parameters inside the hug under `new`, a sole argument included,
while a last-argument arrow prints the same under both.

## callee-arguments-gap-comment

- Why: invariant
- Pin: `tests/fixtures/js/calls/callee-opener-comment.js`, `tests/fixtures/js/comments/line-comment-before-opener.js`, `tests/fixtures/js/comments/comment-in-every-gap.js`, `tests/fixtures/ts/comments/method-name-comment.ts`, `tests/fixtures/js/comments/parameters-own-line-comment.js`, `tests/fixtures/ts/calls/callee-opener-comment.ts`, `tests/fixtures/ts/comments/class-heritage-type-arguments.ts`, `tests/fixtures/ts/comments/before-annotation.ts`
- Conformance:
  - `externals/prettier/js/call-expression/no-argument/no-arguments.js` (the rest: AGENTS.md "Known issues")
  - `externals/prettier/js/last-argument-expansion/edge_case.js`
  - `externals/prettier/typescript/call/callee-comments.ts`
  - `externals/prettier/typescript/class-comment/generic.ts`
  - `externals/prettier/typescript/comments/method_types.ts`

A call's `(` and `<` are delimiters (see AGENTS.md "Head-body and operator gaps (class 3)"), so a comment between the callee and the opener stays on the callee side.

```js
// input
foo /* c */ (a);
foo
// c
(a);
foo
/* c */ (a);

// ours
foo /* c */(a);
foo
  // c
  (a);
foo
  /* c */ (a);

// prettier
foo(/* c */ a);
foo(
  // c
  a,
);
foo(/* c */ a);
```

What follows the comment is indented (#member-line-comment-indent), but for a declaration's `(` or `<`.
The `(` of a `new`, a function, a method, a construct signature or a constructor type and the `[` of a computed member follow the same rule; a line comment right after them stays inside.

Prettier keeps an end-of-line comment there (`foo // c` + `(a)`, the same as ours) but moves a same-line block comment and an own-line comment into the arguments,
where the `(` no longer starts the own-line one's next line (a `-next-line` target lost).
Its function declarations keep the same-line block comment outside (`function foo /* c */(a) {}`).
A function's own-line comment before its `(` stays there too (`function foo` + break + `// c` + break + `(a) {}`); Prettier moves it into the parameters.
Before `<`, Prettier glues an own-line comment back onto the callee's line (`foo// c` + `<T>(a)`); we keep it own-line.
Before an optional call's `?.`, Prettier moves an own-line comment into the arguments as well; we keep it own-line.
A suppression before the `<` keeps the type arguments as written.
The type arguments of a superclass, an `implements` class and an `extends` interface follow the same rule (`class A extends B /* c */<C> {}`); Prettier moves a line-ending comment there behind them (`B<C> /* c */`).
So does the type parameter list of a class or an interface, as a function's (`class A // c` + break + `<T> {}`); Prettier moves the comment behind it (`class A<T> // c`).

## instantiation-expression-parens

- Why: semantics (Prettier's output no longer parses; prettier/prettier#20177, prettier/prettier#20345)
- Pin: `tests/fixtures/ts/parenthesis/instantiation-expression-parens.ts`

```ts
// input (the `#p` line in a method of a class declaring `#p`)
(class {})<string>;
(function () {})<string>;
x = #p in (make<T>) > y;

// ours
(class {})<string>;
(function () {})<string>;
x = #p in (make<T>) > y;

// prettier
class {}<string>;
function () {}<string>;
x = #p in make<T> > y;
```

An instantiation expression keeps the parens its output needs to parse.
Prettier drops the ones that keep a leading `class` / `function` from starting a statement (TypeScript: `Expression expected`),
and the ones around `make<T>` as the right operand of `#p in` before `>` (`make < T >> y`).
It keeps the others since prettier/prettier#20177 and prettier/prettier#20345, as we do; after `export default` see DIVERGENCES.md#export-default-leftmost-parens.

## generic-function-type-after-lt-parens

- Why: semantics (Prettier's output no longer parses)
- Pin: `tests/fixtures/ts/parenthesis/generic-function-type-after-lt-parens.ts`, `tests/fixtures/ts/parenthesis/generic-function-type-after-lt-parens-jsx.tsx`

```ts
// input
var a = < <T>(x: T) => T>f;
var b = <(<T>() => void)>f;
class A extends B< <T>() => T> {}
type G = typeof g< <T>() => T>;

// ours
var a = <(<T>(x: T) => T)>f;
var b = <(<T>() => void)>f;
class A extends B<(<T>() => T)> {}
type G = typeof g<(<T>() => T)>;

// prettier
var a = <<T>(x: T) => T>f;
var b = <<T>() => void>f;
class A extends B<<T>() => T> {}
type G = typeof g<<T>() => T>;
```

A generic function type printed right after a `<` starts with `<<`, which is read as a left shift.
tsc splits it back in most type arguments (`Array<<T>() => T>`, `f<<T>() => T>()`),
but not after the `<` of a type assertion or of the first type argument of a heritage clause (`extends`, `implements`), `typeof` or a JSX element,
so it rejects Prettier's output there.
We keep the type in parens in those positions, as Prettier does for a function type in other ambiguous positions (a union member, an arrow function's return type).
A function type without type parameters, a constructor type (`<new <T>() => T>f`) and a function type nested inside another type don't start with `<` and print as before.

## jsdoc-nullable-type-parens

- Why: semantics (Prettier's output reads as another type, or no longer parses)
- Pin: `tests/fixtures/ts/jsdoc-types/parentheses.ts`

```ts
// input
let a: (?A)[];
let b: (?A)["x"];
let c: (?A) | B;
let d: (?A) & B;
let e: ?(?A);
let f: (?A) extends B ? C : D;
let g: ("a"?)[];
let h: ("a"?) | B;
let i: A extends ("a"?) ? C : D;

// ours
let a: (?A)[];
let b: (?A)["x"];
let c: (?A) | B;
let d: (?A) & B;
let e: ?(?A);
let f: (?A) extends B ? C : D;
let g: ("a"?)[];
let h: ("a"?) | B;
let i: A extends ("a"?) ? C : D;

// prettier
let a: ?A[];
let b: ?A["x"];
let c: ?A | B;
let d: ?A & B;
let e: ??A;
let f: ?A extends B ? C : D;
let g: "a"?[];
let h: "a"? | B;
let i: A extends "a"? ? C : D;
```

A prefix `?` takes the whole type behind it, so `?A[]` is `?(A[])`,
and a postfix one before what can start a type (`[`, `|`, `?`, ...) is read as a conditional type's.
TypeScript reports these types outside a JSDoc comment, but with `jsdoc` the types of a comment print the same way.

## await-yield-identifier-parens

- Why: semantics (prettier/prettier#20041)
- Pin: `tests/fixtures/ts/parenthesis/await-yield-identifier.ts`
- Conformance:
  - `externals/prettier/js/await-expression/await-with-parens.js`
  - `externals/prettier/js/binary-expression/inline-object-array.js`
  - `externals/prettier/js/identifier/await/*`

```ts
// input
x = (await) as X;
x = (await) in y;
(await)(1);

// ours
x = (await) as X;
x = (await) in y;
await(1);

// prettier
x = await as X;
x = await in y;
(await)(1);
```

In a script, `await` and `yield` can be names.
Right before `as`, `satisfies`, `in`, `instanceof` or `of` they always get parens:
TypeScript reads a bare one there as an `await` / `yield` expression, so Prettier's output does not parse. Elsewhere we print none.
Prettier adds them to an `await` that starts a statement, which is not safe:
a `.js` or `.ts` file with no module syntax is parsed as a script, but may run as a module,
where `await (async () => {})()` is valid and `(await)(async () => {})()` is not.

## export-default-leftmost-parens

- Why: uniform-rule (same construct, same output: expression statement)
- Pin: `tests/fixtures/ts/parenthesis/export-default-leftmost-parens.ts`
- Conformance:
  - `externals/prettier/js/export-default/class_instance.js`
  - `externals/prettier/js/export-default/function_tostring.js`
  - `externals/prettier/js/export-default/parentheses/snippet: #9`
  - `externals/prettier/js/export-default/parentheses/snippet: #11`
  - `externals/prettier/js/export-default/parentheses/snippet: #12`
  - `externals/prettier/typescript/as/export_default_as.ts`
  - `externals/prettier/typescript/export-default/function_as.ts`
  - `externals/prettier/typescript/satisfies-operators/export-default-as.ts`
  - `externals/prettier/typescript/instantiation-expression/export-default-class.ts`
  - `externals/prettier/typescript/instantiation-expression/export-default-function.ts`

```ts
// input
export default (class {}).getInstance();
export default (function () {}) as A;

// ours
export default (class {}).getInstance();
export default (function () {}) as A;

// prettier
export default (class {}.getInstance());
export default (function () {} as A);
```

A leading `class`/`function` after `export default` would start a declaration, as at the start of a statement.
We apply the statement rule there, as Prettier does for statements (`(class {}).getInstance();`):
the parens go around the `class`/`function` itself,
or nowhere when an ancestor already prints its own (DIVERGENCES.md#start-token-no-double-parens).
Prettier wraps the whole expression after `export default` instead.
Prettier's wrapping came from a syntax fix (prettier/prettier#6133), whose changelog shows the statement-start shape `export default (function log() {}).toString();`.

## start-token-no-double-parens

- Why: uniform-rule (same construct, same output: outside a statement or arrow body start, after `export default`, sequence and assignment arrow bodies)
- Pin: `tests/fixtures/ts/parenthesis/start-token-no-double-parens.ts`
- Conformance:
  - `externals/prettier/js/identifier/parentheses/let.js`

```ts
// input
(function () {} as A)!;
({} + foo)``;
({}).a, b;
((let)[0] + 1) * 2;
const get = (key: K) => ({ a: 1, b: 2 } as const)[key];

// ours
(function () {} as A)!;
({} + foo)``;
({}.a, b);
(let[0] + 1) * 2;
const get = (key: K) => ({ a: 1, b: 2 } as const)[key];

// prettier
((function () {}) as A)!;
(({}) + foo)``;
(({}).a, b);
((let)[0] + 1) * 2;
const get = (key: K) => (({ a: 1, b: 2 }) as const)[key];
```

When an ancestor gets its own parens, a leading `{`/`function`/`class`/`let[` inside it needs none.
These parens only guard a statement or arrow body start: unlike readability parens (e.g. the IIFE's `(function () {})()`),
Prettier never prints them elsewhere, so the same object lookup idiom prints as ours there (`const get = ({ a: 1, b: 2 } as const)[key];`).
Prettier also drops them under an ancestor's parens after `export default` (`` export default (function () {}.a && b) || c; ``)
and for a sequence or assignment arrow body (`() => ({}.a, 1)`, `() => ({}.a = 1)`),
but not at statement start or for other arrow bodies.

## assignment-class-heritage

- Why: uniform-rule (same construct, same output: a class anywhere else)
- Pin: `tests/fixtures/ts/class/assignment-class-heritage.ts`
- Conformance:
  - `externals/prettier/js/class/assignment.js`
  - `externals/webawesome/carousel/carousel.test.ts`

```ts
// input (printWidth: 80)
DynamicErrorBoundary = class extends (
  React.Component<DynamicErrorBoundaryProps, DynamicErrorBoundaryState>
) {};
const DynamicErrorBoundary2 = class extends (
  React.Component<DynamicErrorBoundaryProps, DynamicErrorBoundaryState>
) {};
someNamespace.longRunningProvider = class extends someNamespace.languages.SignatureHelpProvider {};
const longRunningProvider = class extends someNamespace.languages.SignatureHelpProvider {};
someNamespace.longRunningProviderX = class extends someNamespace.languages.SignatureHelp<Hello> {};
const longRunningProviderXX = class extends someNamespace.languages.SignatureHelp<Hello> {};

// ours
DynamicErrorBoundary = class extends (React.Component<
  DynamicErrorBoundaryProps,
  DynamicErrorBoundaryState
>) {};
const DynamicErrorBoundary2 = class extends (React.Component<
  DynamicErrorBoundaryProps,
  DynamicErrorBoundaryState
>) {};
someNamespace.longRunningProvider = class
  extends someNamespace.languages.SignatureHelpProvider {};
const longRunningProvider = class
  extends someNamespace.languages.SignatureHelpProvider {};
someNamespace.longRunningProviderX = class extends someNamespace.languages
  .SignatureHelp<Hello> {};
const longRunningProviderXX = class extends someNamespace.languages
  .SignatureHelp<Hello> {};

// prettier
DynamicErrorBoundary = class extends (
  (React.Component<DynamicErrorBoundaryProps, DynamicErrorBoundaryState>)
) {};
const DynamicErrorBoundary2 = class extends (React.Component<
  DynamicErrorBoundaryProps,
  DynamicErrorBoundaryState
>) {};
someNamespace.longRunningProvider = class extends (
  someNamespace.languages.SignatureHelpProvider
) {};
const longRunningProvider = class
  extends someNamespace.languages.SignatureHelpProvider {};
someNamespace.longRunningProviderX = class extends (
  someNamespace.languages.SignatureHelp
)<Hello> {};
const longRunningProviderXX = class extends someNamespace.languages
  .SignatureHelp<Hello> {};
```

Prettier breaks the heritage of a class on the right of an assignment (`x = class ...`) its own way (prettier#9341):
it wraps a breaking superclass in parens, around the superclass's own parens too, so that one gets two,
and it never moves `extends` to the next line (prettier#18325 skips that one class).
We print it as Prettier prints the same class anywhere else (each `const` line above, a declaration, an argument):
`extends` moves to the next line for a member expression superclass, the others break inside themselves.
A superclass that cannot break otherwise (an identifier, a member expression with type arguments that cannot break) overflows there, as it does anywhere else.

## text-display-width

- Why: uniform-rule (text width is the display width; oxc#23863, prettier/prettier#19538)
- Pin: `tests/fixtures/js/unicode/text-display-width.js`

```js
// input (printWidth 100; the string is NBSP and ZWNJ (`U+200C`) pairs, as an email preview pads)
const preview = " ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌";

// ours
const preview = " ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌";

// prettier
const preview =
  " ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌ ‌";
```

Zero-width characters count as 0 toward the print width (FORMATTER_POLICY.md "Text width"), so the line above fits.
Prettier counts nonspacing marks as 0 since prettier/prettier#19538 (the Tibetan `ླ`, `U+0FB3`),
but format characters (`U+200B..U+200F`, `U+FEFF`) still as 1, so it breaks.

Prettier measures some width heuristics by a JS `.length`, so a wide character counts 1 there and 2 in ours:
a lone call argument of 14 CJK characters (`translateTheThing(漢字…)`) is short for Prettier's `printWidth * 0.25` and not for ours,
so ours breaks the call's arguments instead of after the `=`.

## html-close-comment-newline

- Why: semantics
- Pin: `tests/fixtures/js/comments/html-close-declaration.cjs`

```js
// input
const
--> comment
value = 2;
/* block */ --> comment

// ours
const
  --> comment
  value = 2;
/* block */
--> comment

// prettier
const --> comment
  value = 2;
/* block */ --> comment
```

A closing HTML comment (`-->`, Annex B) is a comment only at the start of a line.
Prettier inlines it after `const` or `var`, producing a syntax error, and misparses the `let` case as an expression statement.
We always print a line break before `-->`, which also splits a block comment preceding it on the same line, where Prettier's output stays valid.

## string-binary-keyword-class-key

- Why: semantics
- Pin: `tests/fixtures/js/semicolons/binary-keyword-class-key.js`, `tests/fixtures/ts/semicolons/binary-keyword-class-key-quoted.ts`

```js
// input (semi: false)
class A {
  a = 1;
  "in";
}

// ours
class A {
  a = 1;
  in
}

// prettier
class A {
  a = 1
  in
}
```

A class member named `in` or `instanceof` would continue the previous property's value as a binary operator, so the `;` before it is kept.
Prettier checks only an identifier key, but also prints the string key `"in"` unquoted, producing a syntax error.
We check a string key by its value, which also keeps the `;` before a key that stays quoted (TypeScript, `quoteProps: "preserve"`), where Prettier's output stays valid.

## private-member-like-static

- Why: uniform-rule (same construct, same output: `a.b`)
- Pin: `tests/fixtures/js/private-fields/private-member-like-static.js`

```js
// input (printWidth: 80)
foo(someIdentifierName.#privateFieldWithAVeryLongNameThatDoesNotFitOnTheLineEvenAfterBreaking);
this.#Factory.someMethodName(argumentOne).anotherMethodName(argumentTwo).third();
const a = obj.#decorator(someArgument)((aaaaaaaaaaaa, bbbbbbbbbbbbbbbb, cccccccccccccccc) => {
  return a;
});
@A.#decorator a() {}

// ours: the same as `.b`
foo(
  someIdentifierName.#privateFieldWithAVeryLongNameThatDoesNotFitOnTheLineEvenAfterBreaking,
);
this.#Factory.someMethodName(argumentOne)
  .anotherMethodName(argumentTwo)
  .third();
const a = obj.#decorator(someArgument)((
  aaaaaaaaaaaa,
  bbbbbbbbbbbbbbbb,
  cccccccccccccccc,
) => {
  return a;
});
@A.#decorator a() {}

// prettier
foo(
  someIdentifierName
    .#privateFieldWithAVeryLongNameThatDoesNotFitOnTheLineEvenAfterBreaking,
);
this.#Factory
  .someMethodName(argumentOne)
  .anotherMethodName(argumentTwo)
  .third();
const a = obj.#decorator(someArgument)(
  (aaaaaaaaaaaa, bbbbbbbbbbbbbbbb, cccccccccccccccc) => {
    return a;
  },
);
@(A.#decorator) a() {}
```

Both are a non-computed member access, so `.#b` follows every rule of `.b`.
Prettier prints `.b` like ours in all four, only `.#b` differently.
`@A.#decorator` is valid without parens (`DecoratorMemberExpression` accepts a `PrivateIdentifier`).

## member-property-own-line-comment

- Why: invariant
- Pin: `tests/fixtures/js/comments/member-property-own-line-comment.js`
- Conformance:
  - `externals/prettier/js/ignore/issue-10661.js`

```js
// input
x = a
  // comment
  .b;
x = a
  // comment
  .#b;

// ours
x = a
  // comment
  .b;
x = a
  // comment
  .#b;

// prettier
x =
  // comment
  a.b;
x =
  a
    .// comment
    #b;
```

An own-line comment before a member's `.` stays before it, for `.b` and `.#b` alike,
and in a member chain with a call too, where the commented member starts the tail on its own line (`a` + break + `/* c */` + break + `.b.c()`) instead of joining the head,
which prints on one line (Prettier glues it there, `a/* c */` + break + `.b`, then joins them on a second pass).
Prettier moves it before the object for `.b`, and after the `.` for `.#b`: in both the member's `.` no longer starts the line after it (a `-next-line` target lost).

## computed-member-object-paren-break

- Why: uniform-rule (same construct, same output: `(a + b).c` and `(await a)[c]`)
- Pin: `tests/fixtures/js/parenthesis/computed-member-object-paren-break.js`
- Conformance:
  - `externals/prettier/js/ternaries/indent-after-paren.js`

```js
// input (printWidth: 80)
(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb)[c];
(someCondition ? someVeryLongConsequentValueeeeeeeeeeeeeeeeeeee : someVeryLongAlternateValueeeeeeeeeee)[c];

// ours: the same as `.c`
(
  aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa +
  bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
)[c];
(someCondition
  ? someVeryLongConsequentValueeeeeeeeeeeeeeeeeeee
  : someVeryLongAlternateValueeeeeeeeeee
)[c];

// prettier
(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa +
  bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb)[c];
(someCondition
  ? someVeryLongConsequentValueeeeeeeeeeeeeeeeeeee
  : someVeryLongAlternateValueeeeeeeeeee)[c];
```

A binary-like or conditional object of a member breaks its parens the same way for `.c`, `[c]` and `?.[c]`.
Prettier does so for `.c` only, while an `await` / `as` object breaks them for `[c]` too.
The computed property (`a[b + c]`) keeps its own layout.

## single-level-member-no-break

- Why: uniform-rule (same construct, same output: `foo.b`)
- Pin: `tests/fixtures/js/member-expression/single-level-member-no-break.mjs`
- Conformance:
  - `externals/prettier/angular/angular/attributes.component.html` (`printWidth: 1`, `this.a`)

```js
// input (printWidth: 80)
foo.sql`DELETE FROM some_table_with_a_long_name WHERE some_column_name = ${someIdentifierName}`;
this.sql`DELETE FROM some_table_with_a_long_name WHERE some_column_name = ${someIdentifierName}`;
call(super.someVeryLongPropertyNameThatDoesNotFitOnTheLineEvenAfterBreakingXXXXXXXXXXXXXXXXXXXXXXXXX);

// ours: the same as `foo.sql`
foo.sql`DELETE FROM some_table_with_a_long_name WHERE some_column_name = ${someIdentifierName}`;
this.sql`DELETE FROM some_table_with_a_long_name WHERE some_column_name = ${someIdentifierName}`;
call(
  super.someVeryLongPropertyNameThatDoesNotFitOnTheLineEvenAfterBreakingXXXXXXXXXXXXXXXXXXXXXXXXX,
);

// prettier
foo.sql`DELETE FROM some_table_with_a_long_name WHERE some_column_name = ${someIdentifierName}`;
this
  .sql`DELETE FROM some_table_with_a_long_name WHERE some_column_name = ${someIdentifierName}`;
call(
  super
    .someVeryLongPropertyNameThatDoesNotFitOnTheLineEvenAfterBreakingXXXXXXXXXXXXXXXXXXXXXXXXX,
);
```

A single-level member is not split after its object when the object is a single word: an identifier, `this` or `super`.
The break would leave the word alone on its line for a single property, which rarely fits either.
A longer path (`a.b.c`) still breaks into a list of properties.

Prettier keeps it only for an identifier object (prettier/prettier#1036, which has no case for `this` or `super`).
Elsewhere it groups them with an identifier: all three count as a single word for a simple call argument,
and `this` stays attached as a member chain head like a short identifier (`this.foo()` + break + `.bar()`, prettier/prettier#782).

## heritage-keyword-comment

- Why: invariant
- Pin: `tests/fixtures/js/comments/heritage-keyword-comment.js`, `tests/fixtures/ts/comments/heritage-keyword-comment.ts`
- Conformance:
  - `externals/prettier/js/ignore/issue-9335.js` (a `prettier-ignore` there: Prettier's move also formats the superclass it targets)
  - `externals/prettier/typescript/class-comment/class-implements.ts`

```js
// input
class Named extends
// c
B {}
class Cast extends
/** @type {typeof Base} */
(Base) {}

// ours
class Named
  extends
  // c
  B {}
class Cast
  extends
  /** @type {typeof Base} */
  (Base) {}

// prettier
class Named
  // c
  extends B {}
class Cast
  extends /** @type {typeof Base} */
  (Base) {}
```

Prettier's output moves an own-line comment after `extends` before the keyword in a named class (or one with type parameters), so the superclass no longer starts the line after it (a `-next-line` target lost);
for an own-line block comment, a JSDoc cast here, its output is not a fixpoint (a second pass glues the cast onto the `extends` line).
After a class's `implements` or an interface's `extends` its output keeps the comment there (`implements // c` + break + `B` at column 0), but a second pass moves it before the keyword: not a fixpoint either.
Ours keeps a comment after any heritage keyword there, before the first type, on a line of its own when it was (#operator-own-line-comment).
Comments before the keyword trail the name or the type parameters, as Prettier prints them.

## with-object-binary-indent

- Why: uniform-rule (same construct, same output: `while` test; prettier/prettier#20814)
- Pin: `tests/fixtures/js/with/binary-object.js`
- Conformance:
  - `externals/prettier/js/comments/while-like/with.js`

```js
// input
with (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa && bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb && cccccccccccccccccccccccc) {}

// ours
with (
  aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa &&
  bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb &&
  cccccccccccccccccccccccc
) {
}

// prettier
with (
  aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa &&
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb &&
    cccccccccccccccccccccccc
) {
}
```

A binary or logical expression as a `with` object is not indented again inside the parentheses, as Prettier prints an `if`, `while` or `switch` head.
Prettier prints `with` like `while` since prettier/prettier#18795 but its binary printing missed it, fixed on `main` by prettier/prettier#20814.

## adjacent-comment-space

- Why: uniform-rule (same construct, same output: two block comments before any other token)
- Pin: `tests/fixtures/js/comments/arrow.js`
- Conformance:
  - `externals/prettier/js/arrow-function/comments/multiple-comments-before-arrow.js`

```js
// input
f = (a) /* b *//* c */ => a;
y = a /* b *//* c */ + 1;

// ours
f = (a) /* b */ /* c */ => a;
y = a /* b */ /* c */ + 1;

// prettier
f = (a) /* b *//* c */ => a;
y = a /* b */ /* c */ + 1;
```

Prettier keeps the source's spacing before an `=>` only.

## mid-line-block-comment

- Why: uniform-rule (same construct, same output: the comment with no break behind it)
- Pin: `tests/fixtures/js/comments/mid-line-block-comment.js`, `tests/fixtures/ts/comments/mid-line-block-comment.ts`, `tests/fixtures/js/comments/head-body-blocks.js`
- Conformance:
  - `externals/prettier/js/comments-closure-typecast/issue-4124.js`
  - `externals/prettier/js/comments-closure-typecast/issue-8045.js`
  - `externals/prettier/js/comments-closure-typecast/issue-9358.js`
  - `externals/prettier/js/comments/between-head-and-body/between-head-and-body.js`
  - `externals/prettier/js/comments/binary-expressions-block-comments.js`
  - `externals/prettier/js/comments/if.js`
  - `externals/prettier/js/yield-exprsssion/comment.js`
  - `externals/prettier/typescript/arrow-function/comments/issue-11100.ts`
  - `externals/prettier/typescript/union/comments/18389.ts`

```js
// input
x = /* c */
{ state: "presence_state", diff: "presence_diff", more: "more", others: [1, 2] };
y = Number.MAX_SAFE_INTEGER || /* istanbul ignore next */
9007199254740991;
if (a) /* c */
{ b }

// ours
x = /* c */ {
  state: "presence_state",
  diff: "presence_diff",
  more: "more",
  others: [1, 2],
};
y = Number.MAX_SAFE_INTEGER || /* istanbul ignore next */ 9007199254740991;
if (a) /* c */ {
  b;
}

// prettier
x =
  /* c */
  {
    state: "presence_state",
    diff: "presence_diff",
    more: "more",
    others: [1, 2],
  };
y = Number.MAX_SAFE_INTEGER /* istanbul ignore next */ || 9007199254740991;
if (a) /* c */
{
  b;
}
```

The break behind a block comment between a token and the operand it needs, or a head and its body, is the layout's (FORMATTER_POLICY.md "Comment placement", E6):
the same code prints the same with and without it, and the comment stays behind the token.
Prettier lets the break choose the layout behind a `=`, a `:` or a `=>`, and moves the comment before a binary operator, a `?` or a `:`,
where a tool no longer binds it to what follows.

Behind a `|` or a `&` that starts its line the break is kept, as both print one there, but the comment stays with the member it is before.
Prettier moves it behind the previous one, which it then documents:

```ts
// input (= ours)
type A =
  | aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
  | /** about b */
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb;

// prettier
type A =
  | aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa /** about b */
  | bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb;
```

## stray-semicolon-comment-blank-line

- Why: uniform-rule (same construct, same output: a comment on its own line after `foo;`)
- Pin: `tests/fixtures/js/comments/empty-statement.js`
- Conformance:
  - `externals/prettier/js/comments/empty-statements.js`

```js
// input
foo; // first
; // second

bar;

// ours
foo; // first
// second

bar;

// prettier
foo; // first
// second
bar;
```

The blank line behind the comment of a dropped empty statement is kept.

## comment-free-layout-kept

- Why: uniform-rule (comment presence never changes layout)
- Pin: `tests/fixtures/ts/comments/comment-free-layout.ts`
- Conformance:
  - `externals/prettier/js/comments/in-list/dangling-comment-in-list.js`
  - `externals/prettier/js/decorators/export-comments.js`
  - `externals/prettier/typescript/type-parameters-arguments/18041.ts`

A comment does not change where the code around it breaks:

- The decorators and the class behind an `export` take their own lines
- A call stays on the `=` line when only its comment is too long, as `new Call(/* c */)` does in Prettier too
- A type parameter's constraint stays on the `extends` line when a comment follows the default's `=`

```ts
// input
export /* c */ @dec class A {}
export @dec class B {}
call = call(/* call argument long long long long long long long long long long long long long */);
type C<
  R extends B | C = // c
  D
> = R;

// ours
export
/* c */ @dec
class A {}
export
@dec
class B {}
call = call(
  /* call argument long long long long long long long long long long long long long */
);
type C<
  R extends B | C = // c
    D,
> = R;

// prettier
export /* c */ @dec class A {}
export
@dec
class B {}
call =
  call(
    /* call argument long long long long long long long long long long long long long */
  );
type C<
  R extends
    B | C = // c
    D,
> = R;
```

## return-member-comment-no-parens

- Why: uniform-rule (same construct, same output: `x = a` + break + `// c` + break + `.b()`; a comment is no reason for parens; prettier/prettier#2513)
- Pin: `tests/fixtures/js/comments/return-member-own-line-comment.js`, `tests/fixtures/js/yield/issue-16197.js`
- Conformance:
  - `externals/prettier/js/method-chain/comment.js`
  - `externals/prettier/js/optional-chaining/comments.js`
  - `externals/prettier/js/return-statement/comment.js`
  - `externals/prettier/js/throw-statement/comment.js`

```js
// input
function f() {
  return a()
    // c
    .b();
}

// ours
function f() {
  return a()
    // c
    .b();
}

// prettier
function f() {
  return (
    a()
      // c
      .b()
  );
}
```

An own-line comment before a member's `.` adds no parens around the argument of a `return`, a `throw` or a `yield`:
the argument starts on the keyword's line without them.
A comment before the argument itself still does, as the break behind it would end the statement.

## sequence-indent-in-parens

- Why: uniform-rule (same construct, same output: a sequence as an arrow's body, a `return`'s or a unary's argument; prettier/prettier#1749, prettier/prettier#2388)
- Pin: `tests/fixtures/js/sequence-expression/indent-in-parens.js`, `tests/fixtures/js/sequence-expression/nested-sequence.js`

```js
// input (printWidth: 80)
foo((aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(), bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()), d);

// ours
foo(
  (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(),
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()
  ),
  d,
);

// prettier
foo(
  (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa(),
  bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()),
  d,
);
```

The parens of a sequence that breaks hold it as an indented block, whatever is around them, and stay on the line of a `=` or `:` before them.
Prettier does so in an arrow's body, a cast and as the argument of a `return`, a `throw`, a `yield` and a unary, elsewhere the rest lines up with the `(`.
A sequence as a statement keeps its first expression on the line of the `(`, the rest is indented already.

## member-line-comment-indent

- Why: uniform-rule (same construct, same output: a member on its own line because of its width)
- Pin: `tests/fixtures/js/comments/line-comments-apart.js`, `tests/fixtures/js/comments/line-comment-before-opener.js`
- Conformance:
  - `externals/prettier/js/comments/tagged-template-literal.js`
  - `externals/prettier/js/comments/tagged-template-literal/11662.js`
  - `externals/prettier/js/if-statement/condition-break/boolean-expression.js`
  - `externals/prettier/js/multiparser-comments/tagged.js`
  - `externals/prettier/js/template-literals/expressions.js`
  - `externals/prettier/typescript/as/comments/17407.ts`
  - `externals/prettier/typescript/comments/11662.ts`
  - `externals/prettier/typescript/template-literals/member-expression.ts`

```js
// input
a // c
.b;
x = a // c
[b];
a // c
(b);
this.sql`DELETE FROM some_table_with_a_long_name WHERE some_column_name = ${someIdentifierName}`;

// ours
a // c
  .b;
x = a // c
  [b];
a // c
  (b);
this.sql`DELETE FROM some_table_with_a_long_name WHERE some_column_name = ${someIdentifierName}`;

// prettier
a // c
.b;
x =
  a // c
  [b];
a // c
(b);
this
  .sql`DELETE FROM some_table_with_a_long_name WHERE some_column_name = ${someIdentifierName}`;
```

Prettier indents a member on its own line everywhere but behind a line comment.
A `[`, a `(`, type arguments and a template there continue the expression too, behind an own-line comment as well.
The comment is no reason to break after the `=`: the expression breaks at the comment already.

## member-separator-comment-side

- Why: uniform-rule (comment position kept)
- Pin: `tests/fixtures/ts/comments/type-member-separator.ts`
- Conformance:
  - `externals/prettier/typescript/comments/method_types.ts`

```ts
// input (= ours)
interface A {
  a() /* c */;
  b(): void /* c */;
}

// prettier
interface A {
  a(); /* c */
  b(): void /* c */;
}
```

The `;` between type members is a separator, which a comment before it never crosses (AGENTS.md "Token classes").
Prettier moves the comment only behind a method without a return type.

## static-comment

- Why: semantics
- Pin: `tests/fixtures/ts/comments/static-comment.ts`

```ts
// input, ours
class A {
  static // c
  async a() {}
}

// prettier
class A {
  static async // c
  a() {}
}
```

A comment right behind a member's `static` stays there.
Prettier moves it behind the modifiers that follow. A line break behind the last one then makes it a member of its own: a field `async` and a method `a`.

## suppressed-in-needed-parens

- Why: semantics
- Pin: `tests/fixtures/js/comments/suppressed-in-needed-parens.js`

```js
// input
(// prettier-ignore
function () {}  ());

// ours
(
  // prettier-ignore
  function () {}  ()
);

// prettier
// prettier-ignore
function () {}  ();
```

A suppressed expression prints as in the source, without the parens around it.
Where it starts a statement, an `export default` or an arrow body with a `function`, a `class`, a `{` or a `let [`, which starts something else there,
it keeps them: Prettier's output does not parse.

## member-suppression-target

- Why: uniform-rule (a suppression comment targets what follows it)
- Pin: `tests/fixtures/js/comments/member-property-own-line-comment.js`
- Conformance:
  - `externals/prettier/js/ignore/issue-10661.js`

```js
// input
x = a(  1 )
  // prettier-ignore
  .c;

// ours
x = a(1)
  // prettier-ignore
  .c;

// prettier
x = a(  1 )
  // prettier-ignore
  .c;
```

A suppression before a member's `.` does not cover the object before it.
The rule is FORMATTER_POLICY.md "Comment placement", which #union-suppression-whole follows too.

## preserved-object-break-ignored

- Why: invariant (prettier/prettier#19968, prettier/prettier#20307)
- Pin: `tests/fixtures/js/member-chains/last-call-object/last-call-object.js`, `tests/fixtures/ts/parameters/return-type-object/return-type-object.ts`, `tests/fixtures/ts/type-assertion-object/type-assertion-object.ts`
- Conformance:
  - `externals/prettier/js/function-first-param/function_expression.js`
  - `externals/prettier/js/method-chain/multiple-members.js`
  - `externals/webawesome/include/include.test.ts`
  - `externals/appwrite-console/git/productionBranchFieldset.svelte`
  - `externals/appwrite-console/git/repositories.svelte`
  - `externals/appwrite-console/git/selectRootModal.svelte`

```ts
// input
const { error } = await client.from("sent_messages").insert({
  id: sid, account_id: accountId, subject: "x", body: "x", message_id: id });
async function load(row: Row): Promise<{
  row: Row; bundle: CredentialBundle; accessToken: string; version: number }> {}

// ours (as Prettier without the breaks behind the `{`)
const { error } = await client
  .from("sent_messages")
  .insert({
    id: sid,
    account_id: accountId,
    subject: "x",
    body: "x",
    message_id: id,
  });
async function load(
  row: Row,
): Promise<{
  row: Row;
  bundle: CredentialBundle;
  accessToken: string;
  version: number;
}> {}

// prettier
const { error } = await client.from("sent_messages").insert({
  id: sid,
  account_id: accountId,
  subject: "x",
  body: "x",
  message_id: id,
});
async function load(row: Row): Promise<{
  row: Row;
  bundle: CredentialBundle;
  accessToken: string;
  version: number;
}> {}
```

Under `objectWrap: preserve`, Prettier's first pass breaks an object that does not fit, and its next pass reads that break as the author's:
a member chain whose last call holds the object joins then, a single parameter before a return type holding it hugs, and a type assertion loses its parens.
The break behind the `{` keeps the object broken in ours too, but the layout around it is the one of the same code without it.
