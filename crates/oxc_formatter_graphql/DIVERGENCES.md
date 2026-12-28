# Known divergences

Admission reasons and rules: see `crates/oxc_formatter_core/FORMATTER_POLICY.md` "Known divergences".

## comment-after-keyword

- Why: uniform-rule (comment position kept)
- Pin: `tests/fixtures/graphql/comments-inside-node-spans.graphql`

```graphql
# input
"d" type # c
A {
  f: String
}

# ours
"d"
type # c
A {
  f: String
}

# prettier
"d" # c
type A {
  f: String
}
```

Prettier's attachment pulls the comment backwards across the `type` keyword (user content) onto the description's line.

## own-line-comment-after-description

- Why: invariant
- Pin: `tests/fixtures/graphql/comments-inside-node-spans.graphql`

```graphql
# input
"d"
# c
type A {
  f: String
}

# ours
"d"
# c
type A {
  f: String
}

# prettier
"d"
type # c
A {
  f: String
}
```

Prettier's attachment pushes the comment forward onto the `type` keyword's line, so `type` no longer starts the line after it (a `-next-line` target lost).

## fields-block-opener-comment

- Why: uniform-rule (opener rule)
- Pin: `tests/fixtures/graphql/comment-after-opening-delimiter.graphql`

```graphql
# input
type B implements I @d { # c
  f: Int
}

# ours
type B implements I @d {
  # c
  f: Int
}

# prettier
type B implements I
  @d { # c
  f: Int
}
```

A comment right after an opening `{` leads the first item, as in a selection set or `schema` block (Prettier agrees there: no node precedes the comment inside the parent).
In a `type` / `interface` / `input` / `enum` / `extend` block the comment follows the name, an interface or a directive,
so Prettier's attachment makes it that node's trailing comment and `lineSuffix` carries it to the line end past `{`;
the `breakParent` it adds pushes a preceding directive onto its own line.

## argument-list-opener-comment

- Why: uniform-rule (opener rule)
- Pin: `tests/fixtures/graphql/comment-after-opening-delimiter.graphql`

```graphql
# input
query T { a( # c
  x: 1) }

# ours
query T {
  a(
    # c
    x: 1
  )
}

# prettier
query T {
  a(x: 1) # c
}
```

Prettier's attachment makes the comment a trailing of the field name and `lineSuffix` carries it past `(x: 1)`; ours follows the opener rule.
Same class: `query R( # c` -> `query R($a: Int) { # c`, `directive @d( # c` -> `directive @d(a: Int) on FIELD # c`.

## trailing-comment-before-continuation

- Why: uniform-rule (comment position kept)
- Pin: `tests/fixtures/graphql/comments-inside-node-spans.graphql`, `tests/fixtures/graphql/union-member-comments.graphql`

```graphql
# input
type A # c
implements B {
  f: String
}

# ours
type A # c
implements B {
  f: String
}

# prettier
type A implements B { # c
  f: String
}
```

Prettier's attachment scatters the comment to the line end, across `implements B {`; same class: `f(x) # c` + break + `: T` is pulled inside the parens (`x # c` before the `)`); ours keeps the position in both.
A comment after a union member's `|` is another: Prettier pulls `| # a` + break + `A` across the `|` onto the previous line (`union U = # a`).

## union-member-own-line-comment

- Why: invariant (prettier/prettier#20848)
- Pin: `tests/fixtures/graphql/union-member-comments.graphql`

```graphql
# input
union U =
  # a
  | A
  # b
  | B

# ours
union U =
  # a
  | A
  # b
  | B

# prettier
union U =
  | # a
  A
  | # b
  B
```

An own-line comment before a member's `|` stays before it, so the line after the comment still starts with the member (a `-next-line` target).
Prettier's attachment makes it the name's leading comment, across the `|`, which is not a fixpoint:
its second pass moves it again, to the end of the previous line (`union U = # a`).
With another comment after the `|`, it also swaps the two (`# b` + break + `| # c` prints `# c` first).

A comment after the `|` stays there, and the name is aligned with it (`| # a` + break + `    A`).
Prettier prints the name at the `|`'s column where the comment is on a line of its own, again not a fixpoint (`union U = # a`).

## type-inner-comment-merge

- Why: invariant
- Pin: `tests/fixtures/graphql/type-inner-comments.graphql`

```graphql
# input
type T {
  merged: String
    # a
    ! # b
}

# ours
type T {
  merged: String!
  # a
  # b
}

# prettier
type T {
  merged: String!
  # a # b
}
```

Prettier's output merges the two comments into one (`# a # b` re-parses as a single comment), which loses a comment.
Both print after the type, as every comment inside a type does (the policy's unit rule); ours starts the trailing one on its own line.

## type-opener-comment

- Why: uniform-rule (unit rule)
- Pin: `tests/fixtures/graphql/type-inner-comments.graphql`

```graphql
# input
type T {
  a: [ # c
    String]
}

# ours
type T {
  a: [String] # c
}

# prettier
type T {
  a: [# c
  String]
}
```

A type is a unit (AGENTS.md "Comments"): a comment after a list type's `[` prints after the whole type, as one before a closer does,
keeping its line relation to the `[`.
Prettier's attachment makes it the name's leading comment, glued to the `[`, with the name and closers on the next line.

## string-escapes-kept

- Why: uniform-rule (escapes kept as written; prettier/prettier#20801)
- Pin: `tests/fixtures/graphql/string-escapes.graphql`
- Conformance:
  - `externals/prettier/graphql/string/carriage-return.graphql`

```graphql
# input
{ f(a: "\u{1F600} \uD83D\uDE00 \u000D \u{2028} \b") }

# ours
{
  f(a: "\u{1F600} \uD83D\uDE00 \u000D \u{2028} \b")
}

# prettier
{
  f(a: "😀 😀 \r <U+2028> <U+0008>")
}
```

`oxc_formatter` (JS) and `oxc_formatter_css` keep every escape as written but the quote escapes their re-quoting touches (`'it\'s'` → `"it's"`), as Prettier's rationale states ("Prettier maintains the way your string is escaped").
GraphQL has one quote kind, so a regular string prints as its source text.
Prettier at the pin re-encodes the cooked value instead, printing invisible characters raw (shown as `<U+...>` above); Prettier `main` follows the rule since prettier/prettier#20801.

## comments-only-document

- Why: uniform-rule (same construct, same output: a comments-only `gql` template in JS; prettier/prettier#6145)
- Pin: `tests/fixtures/graphql/comments-only.graphql`

```graphql
# input
# import A from "a.graphql"



# import B from "b.graphql"

# ours
# import A from "a.graphql"

# import B from "b.graphql"

# prettier: SyntaxError: Syntax Error: Unexpected <EOF>, the input is left as-is
```

The spec and graphql-js require a definition, but `# import` lines are a tooling convention and a file may hold nothing else.
`oxc-graphql-parser` accepts it (its AGENTS.md "Syntax").
