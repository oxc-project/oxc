# Optimization Catalog

Overview of implemented optimization families. Examples illustrate individual
transforms; other passes may further simplify or remove the shown output.

Many optimizations rely on [`oxc_ecmascript`](../../oxc_ecmascript) for ECMAScript operations like constant evaluation, type conversion, and side effect analysis.

## Current Optimizations

### Constant Folding

**Module**: `fold_constants/`
**Size Impact**: High
**Description**: Evaluates expressions at compile time using `oxc_ecmascript::constant_evaluation`

<!-- prettier-ignore-start -->
```javascript
// Before
2 + 3;
"a" + "b";

// After
5;
"ab";
```
<!-- prettier-ignore-end -->

### Dead Code Elimination

**Module**: `remove_dead_code.rs`
**Size Impact**: Very High
**Description**: Removes unreachable code

```javascript
// Before
if (false) {
  console.log("never runs");
}

// After
// (removed entirely)
```

### Control Flow Optimization

**Module**: `minimize_conditions.rs`, `minimize_if_statement.rs`
**Size Impact**: Medium-High
**Description**: Simplifies conditional logic and if statements

```javascript
// Before
if (x) return true;
else return false;

// After
return !!x;

// Before
if (a) b();

// After
a && b();
```

### Expression Simplification

**Module**: `minimize_logical_expression.rs`, `minimize_not_expression.rs`
**Size Impact**: Medium
**Description**: Simplifies boolean, logical, and negation expressions

```javascript
// Before
!(!x || !y);

// After
!!(x && y);

// Before
!!true;

// After
true;
```

### Syntax Substitution

**Module**: `substitute_alternate_syntax.rs`
**Size Impact**: High
**Description**: Uses shorter equivalent syntax leveraging `oxc_ecmascript` type conversions

```javascript
// Before
true;
false;
undefined;

// After
!0;
!1;
void 0;
```

### Property Access Optimization

**Module**: `convert_to_dotted_properties.rs`
**Size Impact**: Medium
**Description**: Converts bracket notation to dot notation when safe

```javascript
// Before
obj["property"];

// After
obj.property;
```

### Template Literal Optimization

**Module**: `fold_constants/template.rs`, `substitute_alternate_syntax.rs`
**Size Impact**: Medium
**Description**: Simplifies template literals

<!-- prettier-ignore-start -->
```javascript
// Before
`hello ${"world"}`;

// After
"hello world";
```
<!-- prettier-ignore-end -->

### Built-in Method Replacement

**Module**: `replace_known_methods.rs`
**Size Impact**: High
**Description**: Optimizes known built-in method calls

```javascript
// Before
Math.pow(2, 3);

// After
2 ** 3;
```

### For Statement Optimization

**Module**: `minimize_for_statement.rs`
**Size Impact**: Low-Medium
**Description**: Optimizes for loops

```javascript
// Before
for (;;) {}

// After
for (;;);
```

### Statement-Level Optimizations

**Module**: `minimize_statements.rs`
**Size Impact**: Medium
**Description**: Combines and simplifies statements

<!-- prettier-ignore-start -->
```javascript
// Before
a();
b();

// After (with sequences option)
a(), b();
```
<!-- prettier-ignore-end -->

### Unused Code Removal

**Module**: `remove_unused_declaration.rs`, `remove_unused_expression.rs`
**Size Impact**: High
**Description**: Removes unused variables and simplifies unused expressions

```javascript
// Before
let unused = 5;
console.log("hello");

// After
console.log("hello");

// Before
[1, 2, fn()]; // unused array with side effects

// After
fn(); // keep only side effects
```

### Normalization

**Module**: `normalize.rs`
**Size Impact**: Enables other optimizations
**Description**: Converts code to canonical form

```javascript
// Example: while -> for conversion
// Before
while (true) {}

// After
for (;;) {}
```

### Conditional Expression Optimization

**Module**: `minimize_conditional_expression.rs`
**Size Impact**: Medium
**Description**: Optimizes ternary operators

```javascript
// Before
x ? true : false;

// After
!!x;
```

### Boolean Context Optimization

**Module**: `minimize_expression_in_boolean_context.rs`
**Size Impact**: Low-Medium
**Description**: Simplifies expressions in boolean contexts

```javascript
// Before
if (!!x) {
  run();
}

// After
if (x) {
  run();
}
```

### Variable Inlining

**Module**: `inline.rs`, `inline_function.rs`, `minimize_statements.rs`
**Size Impact**: Medium
**Description**: Propagates known constants and inlines eligible single-use variables

```javascript
// Before
const x = 5;
console.log(x);

// After
console.log(5);
```

`inline_function.rs` can move a single-use arrow to its call site, where
[IIFE simplification](#iife-simplification) can fold the call. For `const` and
`let`, the [no TDZ violation](./ASSUMPTIONS.md#no-tdz-violation) assumption
allows a call inside a later function declaration. A hoisted function can
observe a `var` binding as `undefined` before its initializer runs, so `var`
arrows keep the same ordering restrictions as `var` function expressions.

### Inlining functions with multiple calls

[`inline_call`](../src/peephole/inline_call/mod.rs) considers local function declarations, arrows and anonymous
function expressions with one return expression. Stable locals and small
primitive literals can be read repeatedly, out of order or only on one branch.
For example, `square(a)` can become `a*a` when `a` is an unchanged parameter,
while `square(next())` must evaluate `next()` only once.

Other arguments must run once in their original order before the body can
throw, run user code or skip a read. For a helper that returns its second
parameter, `second(f(), g())` can become `(f(), g())`. Returning the first
parameter instead would require saving the result of `f()` across `g()`.

In `x & ~y`, both arguments are read before applying `~`, while
`~x & y` could throw before the second argument runs.

```javascript
// Before
function remove(x, y) {
  return x & ~y;
}
use(remove(a(), b()), remove(c(), d()));

// After
use(a() & ~b(), c() & ~d());
```

The inliner compares the cost of the call syntax with the operators, literals,
parentheses, required spaces and extra argument copies in the replacement.
It assumes one-byte mangled names. It can inline a call that shrinks
even if the function escapes. If every reference is an eligible call and unused
bindings can be removed, the remaining calls can grow by less than the size of the
declaration in total.

Normalization estimates the cost before the first compression pass. The
compressor checks binding stability and initialization order before rewriting
calls. It can reconsider a helper when folding shortens its body. Spreads and
optional calls are outside this pass.

In strict code, a captured variable must resolve to the same binding at the
call site and a global must remain unshadowed. Inlining preserves the lookup
at each call. For example, `x => x - offset` can take an argument that changes
`offset`, while `x => offset - x` would read it before the change.

Assignments and updates can target a captured mutable variable or a named
property of a captured object. Calls must be in the binding's declaring
scope. For `x => sum += x`, a stable argument can move
past the read of `sum`. An argument like `resetSum()` must run first, so
the call stays. Writes to parameters and globals are excluded.

The pass also accepts comma expressions, optional property reads and `typeof`. A helper returning
`typeof x` can take a stable local, but passing an undeclared name must
still throw when evaluating the argument.

In sloppy scopes, operations that can invoke user code keep the helper frame
because a getter or coercion can observe it through `Function.caller`.

When direct substitution would repeat or reorder effects, the inliner can
promote parameters of a local function declaration to temporary variables.
Every remaining use must be a direct call in the same strict function scope.
The estimated cost of the assignments and declarations must fit within the
saving from removing the helper.

A slot holds its value from the end of argument evaluation through the
inlined body. In `square(square(next()))` both calls can use one slot.
In `sub(first(), square(next()))` the inner call needs a different slot
because the value of `first()` is still live. If there aren't enough
parameters to promote, keep the calls.

### Switch Statement Optimization

**Module**: `minimize_switch_statements.rs`
**Description**: Removes unreachable cases for known discriminants; related switch
folding is dispatched from `peephole/mod.rs`.

### Unused Private Member Removal

**Module**: `remove_unused_private_members.rs`
**Description**: Removes eligible unused private class members.

### IIFE Simplification

**Module**: `iife.rs`
**Description**: Simplifies eligible immediately invoked function expressions,
including empty bodies and arrows and ordinary functions with a single
expression or return. For example, `(function () { log() })()` becomes
`log()` as a statement and `(log(), void 0)` when its result is used.
For nonempty bodies, parameters must be plain identifiers. Unused arguments
still run left to right before the body: `(x => log())(first(), second())`
becomes `first(), second(), log()`. A directly returned parameter can forward
the last argument (`(x => x)(read())` becomes `read()`) or `void 0` if omitted.
Single-use primitive literals can also move into the body: `(x => log(x))(1)`
becomes `log(1)`. When only one parameter is used, its argument can move to
the first operation in the body if all later arguments are primitive literals.
For example, `(x => x.run())(read())` becomes `read().run()`, but
`(x => log(x))(read())` stays wrapped because `read()` must run before the
lookup of `log`.
Spread arguments are supported only for empty bodies.
Ordinary functions keep their wrapper when the expression depends on the
function's name, `this`, `arguments`, `new.target`, or direct `eval`. Nested
arrows inherit those bindings; nested ordinary functions have their own.

A standalone IIFE can become a block that binds simple parameters with
`let`. Omitted parameters start as `undefined` on each invocation, including
inside loops. Extra arguments run after the supplied parameter initializers
and before the body. For example, `(x => { if (!x) throw fail(); save(x) })(read(), extra())`
becomes `{ let x = read(); extra(); if (!x) throw fail(); save(x) }`.
If a body declaration would shadow a name in an argument, the body keeps
its own nested block.

A standalone call discards the final return value but keeps its effects.
For a directly returned call, the block must end in a `return` so execution
cannot fall through into the caller. The inliner keeps wrappers with
`var`, early returns, directives or direct `eval`.

## Ideas for Further Optimization

These are possible future directions, not implemented features or commitments.
The minifier accepts JavaScript; TypeScript enum lowering belongs in the transformer.

### From Closure Compiler

- **Cross-module constant propagation**: Track constants across files
- **Advanced function inlining**: Inline functions when beneficial
- **Enum unboxing**: Replace enum objects with primitives
- **Property collapsing**: Flatten nested property access
- **Method devirtualization**: Direct method calls when possible

### From Terser

- **Advanced array/object patterns**: Recognize and optimize patterns
- **String optimizations**: Join strings, optimize concatenation
- **RegExp optimizations**: Simplify regular expressions

### From esbuild

- **CSS-in-JS optimization**: Optimize styled components
- **Import optimization**: Remove unused imports
- **Enum-like object inlining**: Replace JavaScript object property access with values

## Size Optimization Techniques

1. **Multiple passes**: Run optimizations until fixed-point or the iteration limit
2. **Optimization ordering**: Some optimizations enable others
3. **Pattern matching**: Recognize common code patterns
4. **Syntactic substitution**: Always prefer shorter forms
5. **Exhaustive application**: Apply everywhere possible

## How Optimizations Interact

Some optimizations enable others:

- **Normalization** → enables better pattern matching
- **Constant folding** → enables dead code elimination
- **Inlining** → enables further constant folding
- **Dead code removal** → enables more inlining

Repeated passes let implemented optimizations expose further opportunities, subject
to safety checks, options, and the iteration limit.
