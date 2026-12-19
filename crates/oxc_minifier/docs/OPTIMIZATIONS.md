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

A block that only exists for its `let` and `const` declarations is merged into
the statements around it, except in a `switch` case. A name that is already taken there is changed, unless
`keep_names` is enabled. This lets the declarations join others and lets the
statements join with those around the block.

```javascript
// Before
let a = first();
{
  let b = second();
  use(a, b);
}

// After
let a = first(),
  b = second();
use(a, b);
```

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

### Multi-Use Function Inlining

**Module**: `inline_multi_use.rs`
**Size Impact**: Medium. Largest for code that wraps field access or bit
operations in small helpers.
**Description**: Replaces every call to a small function with its body and
removes the function

```javascript
// Before
function mergeLanes(a, b) {
  return a | b;
}
function update(fiber, root, lane) {
  fiber.lanes = mergeLanes(fiber.lanes, lane);
  root.pendingLanes = mergeLanes(root.pendingLanes, lane);
}

// After
function update(fiber, root, lane) {
  ((fiber.lanes |= lane), (root.pendingLanes |= lane));
}
```

The body must be a single expression or `return`. The function is inlined only
if all of these hold, because otherwise it could not be removed and the output
would grow:

- Every reference to it is a call, and each call's arguments can move into the
  body by the rules in [IIFE Simplification](#iife-simplification).
- The estimated size of the inlined bodies is at most that of the function and
  its calls. The estimate counts every local name as one byte, so it is the same
  for mangled input.
- It is a function declaration, or the initializer of a `let` or `const`, in
  strict mode code. A function in a `var` is `undefined` until it is assigned.
- The body does not use `this`, `arguments`, `new.target`, private names, tagged
  templates or direct `eval`, and does not create functions or classes.

A local at the call that would capture a name in the body is renamed, unless
`keep_names` is enabled.

A function declaration with a `/** @noinline */` comment is never inlined, also
if it is only called once. Closure Compiler supports the same comment. Libraries
use it for functions that should show up in stack traces and profiles. A
`/* @__NOINLINE__ */` comment on a call keeps a function with several callers.

### Variable Reuse

**Module**: `reuse_variables.rs`
**Size Impact**: Medium. Largest for long functions with many variables.
**Description**: Stores a variable in a parameter or variable that is not needed
anymore, and removes assignments whose value is never read

```javascript
// Before
function update(fiber, props) {
  let child = clone(fiber.child, props);
  child.return = fiber;
  let next = child.sibling;
  return [next, next.index];
}

// After
function update(fiber, props) {
  return (
    (props = clone(fiber.child, props)),
    (props.return = fiber),
    (fiber = props.sibling),
    [fiber, fiber.index]
  );
}
```

This saves declarations, and code without declarations can join the expressions
around it. Fewer names also make mangled names shorter.

Two variables can share a binding unless one is written while the other still
holds a value that is needed. A backward walk over each function finds that out,
including for loops, `switch`, labels, and exceptions, which can leave a `try`
block at any expression. Variables stay apart if any of these hold:

- A closure captures one of them, because it can run at any time.
- One is bound by a pattern, `catch`, or the head of a `for-in` or `for-of`.
- One relies on being `undefined` before its first assignment.
- An anonymous function or class is assigned to one, because that takes its name.
- The function uses direct `eval`, or `with`, or has parameters other than plain
  identifiers.

It runs in the third pass and whenever no other optimization finds anything to
do. Doing it sooner would hide values, which are only known for variables that are
written once. It is disabled if `unused` is not
`true`.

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
Arguments that are read can move into the body when nothing can observe the
difference (`inline_call.rs`). The body is checked in evaluation order:

- Primitive literals can move anywhere. `(x => log(x))(1)` becomes `log(1)`.
- Bindings that are never written, and `this`, can move anywhere and replace
  several reads. `((a, b) => a === b || a.id === b.id)(x, y)` becomes
  `x === y || x.id === y.id`.
- Any other argument must be read exactly once. If it has side effects, it must
  also be read unconditionally, in argument order, and before the body does
  anything else observable. `((a, b) => a - b)(x(), y())` becomes `x() - y()`,
  but `(x => log(x))(read())` stays wrapped because `read()` must run before the
  lookup of `log`.

Spread arguments are supported only for empty bodies.
Ordinary functions keep their wrapper when the expression depends on the
function's name, `this`, `arguments`, `new.target`, or direct `eval`. Nested
arrows inherit those bindings; nested ordinary functions have their own.

A body with more than one expression needs a place for statements
(`splice_iife.rs`). That is a call whose value is discarded, returned, or
assigned to a variable, including as a part of a sequence, `&&`, `||` or `?:`:

```javascript
// Before
let size = (function (node) {
  let box = node.box;
  return box.right - box.left;
})(item.node);

// After
let size,
  box = item.node.box;
size = box.right - box.left;
```

The wrapper stays if the body has directives, labels, `var`, or function
declarations, or uses the function's own bindings. It also stays if the body returns anywhere but
at its end, unless the call is returned itself.

## Ideas for Further Optimization

These are possible future directions, not implemented features or commitments.
The minifier accepts JavaScript; TypeScript enum lowering belongs in the transformer.

### From Closure Compiler

- **Cross-module constant propagation**: Track constants across files
- **Advanced function inlining**: Copy functions with several statements to several callers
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
