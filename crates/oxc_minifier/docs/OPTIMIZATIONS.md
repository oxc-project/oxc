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

[`inline_call`](../src/peephole/inline_call/mod.rs) considers local function
declarations, arrows and anonymous function expressions. Normalization previews
calls before the first rewrite. Each compression pass validates the binding and
checks that the function is initialized at the call site.

```javascript
// Before
function remove(x, y) {
  return x & ~y;
}
use(remove(a(), b()), remove(c(), d()));

// After
use(a() & ~b(), c() & ~d());
```

**When is it smaller?**
The [cost estimate](../src/peephole/inline_call/cost.rs) accounts for both the
call and the function declaration. In the example, each argument appears once
on each side. The one-byte function name, parentheses and comma in `f(x,y)`
cost four bytes. The two operators in `x&~y` cost two. Other calls may need
parentheses, spaces or extra copies of an argument. A call that shrinks can
be rewritten even if the function escapes.
Larger replacements require every reference to be accounted for. Their total
growth must be smaller than the declaration that can then be removed.

**When is substitution safe?** [Analysis](../src/peephole/inline_call/analysis.rs)
records reads in evaluation order and where the body can first throw, run user
code or skip a read. In `x & ~y`, both arguments run before `~`. In `~x & y`,
coercing `x` could throw before the second argument runs.
[Argument planning](../src/peephole/inline_call/arguments.rs) checks each call
for stable values that can move or repeat, preserves unused argument effects
and verifies that captured names still resolve to the same bindings.
[Substitution](../src/peephole/inline_call/substitute.rs) moves the original
argument on its last use and creates fresh references for copied reads.

Two rewrites also need the enclosing statement list.

- [Temporary variables](../src/peephole/inline_call/temporaries.rs) let calls
  such as `square(next())` evaluate `next()` once before two reads. The inliner
  prices the assignments and shared slots across all sites in the caller.
- [Statement inlining](../src/peephole/inline_call/statements.rs) handles small
  control-flow bodies, including a guard that throws. It can lift a call from
  an unconditional prefix of an expression, preserving earlier effects and
  whether the caller uses the result.

Both rewrites require a strict caller and removable helper declaration. In
sloppy scopes, a getter or coercion can observe the helper frame through
`Function.caller`, limiting which bodies can be substituted.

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
