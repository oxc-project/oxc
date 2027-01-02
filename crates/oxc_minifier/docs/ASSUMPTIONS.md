# Minifier Assumptions

The Oxc minifier makes certain assumptions about JavaScript code to achieve optimal compression. These assumptions are standard for typical JavaScript but may not hold for unusual code patterns.

These assumptions are validated using ECMAScript operations from [`oxc_ecmascript`](../../oxc_ecmascript), which implements spec-compliant behavior for type conversions, side effect analysis, and constant evaluation.

## Core Assumptions

These assumptions are held regardless of the options.

### No Monkey-Patching Built-ins

[Built-in objects and their methods and properties](https://tc39.es/ecma262/multipage/global-object.html#sec-global-object) behave as specified in ECMAScript.

```javascript
// The minifier assumes this never happens:
Array.prototype.push = function () {
  console.log("hijacked!");
};
Object.defineProperty(Number.prototype, "toString", { value: () => "hijacked!" });
```

### No `document.all` Usage

The deprecated [`document.all`](https://tc39.es/ecma262/multipage/additional-ecmascript-features-for-web-browsers.html#sec-IsHTMLDDA-internal-slot) with its special typeof behavior is not used.

```javascript
// The minifier assumes this never happens:
typeof document.all === "undefined"; // true in browsers
document.all && console.log("exists but falsy");
```

### No `with` Statement

Code does not use `with` statements which create ambiguous scope.

```
// The minifier assumes this never happens:
with (obj) {
  x = 1; // Is this obj.x or a global x?
}
```

### Coercion Methods Are Pure

`.toString()`, `.valueOf()`, and `[Symbol.toPrimitive]()` have no side effects. The minifier uses `oxc_ecmascript` type conversion utilities that assume standard coercion behavior.

```javascript
// The minifier assumes this never happens:
const obj = {
  toString() {
    console.log("side effect!");
    return "";
  },
};
String(obj); // Would trigger side effect
```

### No TDZ Violation

Code doesn't violate Temporal Dead Zones.

```javascript
// The minifier assumes this never happens:
console.log(x); // TDZ violation
let x = 1;
```

### No errors from Array/String/TypedArray Maximum Length

Creating strings, arrays, or typed arrays that exceed maximum length can be moved or removed.

```javascript
// The minifier may change when this error occurs:
try {
  new Array(2 ** 32); // RangeError
} catch {
  console.log("caught");
}
```

This also lets an unused `new Int8Array(n)` (or any TypedArray) with a numeric-literal `n` be dropped: a valid length allocates a zeroed buffer with no observable effect, and a too-large literal only throws a maximum-length `RangeError`. A non-literal, negative (`new Int8Array(-1)`), `BigInt` (`new Int8Array(0n)`), or object argument is kept.

For `ArrayBuffer`, this assumption covers backing-store allocation failures after successful length conversion. The [constructor](https://tc39.es/ecma262/multipage/structured-data.html#sec-arraybuffer-length) converts its length with [ToIndex](https://tc39.es/ecma262/multipage/abstract-operations.html#sec-toindex) before allocating its backing store with [CreateByteDataBlock](https://tc39.es/ecma262/multipage/ecmascript-data-types-and-values.html#sec-createbytedatablock). An unused `new ArrayBuffer(9007199254740991)` can therefore be dropped even if the engine cannot allocate it. Invalid lengths such as `-1`, `Infinity`, `9007199254740992`, `BigInt`, or `Symbol` are still kept. The current analysis also keeps unknown lengths and calls with an options argument.

### No errors from BigInt size limits

The minifier assumes that BigInt results fit within the engine's size limit. It may move or remove an unused operation such as `2n ** 9007199254740992n` or `1n << 9007199254740992n`, even if the engine would throw a `RangeError` because the result is too large.

This assumption excludes errors such as division by zero (`1n / 0n`) and negative exponents (`2n ** -1n`).

### Argument coercion in pure built-in calls

For built-ins such as `parseInt`, `Math.abs`, and `String.fromCharCode`, the minifier assumes that converting an argument of unknown type to a string or number will not throw. It can therefore remove a call if its result is unused and evaluating the arguments has no side effects.

At runtime, `ToString` throws a `TypeError` for a Symbol, and `ToNumber` throws for a Symbol or BigInt. When the minifier knows an argument is a BigInt, it keeps calls that apply `ToNumber` to it, such as `Math.abs(0n)` and `isNaN(0n)`.

```javascript
// dep.mjs contains `export const zero = 0n;`
import { zero } from "./dep.mjs";

String.fromCharCode(zero); // May be removed before the bundler links the modules.
String.fromCharCode(0n); // Kept because the argument is a known BigInt.
```

This assumption also applies inside `try` blocks. If the minifier removes the call, its conversion error will never reach the `catch` block.

The minifier also checks for other errors in specific built-ins.

- `String.fromCodePoint(cp)` with a code point outside `[0, 0x10FFFF]` (`String.fromCodePoint(-1)`) — an "invalid code point" `RangeError`, distinct from the droppable maximum-length errors above.
- A missing or invalid required argument (`String.raw()`, `Symbol.keyFor()`, `URL.canParse()`).

### No side effects from extending a class

Extending a class does not have a side effect.

```javascript
const v = [];
class A extends v {} // TypeError
```

### Variables declared in direct `eval` are not referenced outside the eval

Variables declared in direct `eval` are not referenced outside the eval, which is only allowed in non-strict mode.

```javascript
// The minifier assumes this never happens:
eval("var x = 1");
console.log(x); // 1
```

### Known globals exist and are side-effect-free to access

Accessing known global identifiers (e.g. `Math`, `Array`, `Object`, `console`, `document`, `window`, DOM classes, etc.) does not throw a `ReferenceError` and has no side effects. The identifier list is based on Rolldown's `GLOBAL_IDENT` set, which mirrors Rollup's [`knownGlobals`](https://github.com/rollup/rollup/blob/e3d65918b7527c24093534d9f8a10e715f6c30c3/src/ast/nodes/shared/knownGlobals.ts#L171), and includes browser/host-specific APIs intentionally.

Reading known static data properties on standard built-ins (e.g. `Math.PI`, `Object.keys`, `Array.isArray`, `Array.prototype`) and known data properties on their `.prototype` objects (e.g. `Object.prototype.hasOwnProperty`, `Array.prototype.indexOf`) is also treated as side-effect-free. This relies on two assumptions:

- Built-ins and their prototypes are not monkey-patched or polyfilled with side-effectful accessors.
- Reading a newer standard data property that is absent on an older engine evaluates to `undefined` without side effects.

The same reads through the global `globalThis` (e.g. `globalThis.Array`, `globalThis.Math.PI`) are treated the same way. Unknown properties of `globalThis` may be getters, so reading them remains potentially side-effectful.

Brand-checked, throwing, and legacy accessors — such as `Function.prototype.caller`, `Function.prototype.arguments`, `Object.prototype.__proto__`, `Map.prototype.size`, `Set.prototype.size`, `Symbol.prototype.description`, `ArrayBuffer` / `DataView` / TypedArray prototype getters, `RegExp` static and prototype getters, `Error.prototype.stack`, `URL` prototype getters, and `URLSearchParams.prototype.size` — are excluded and remain treated as potentially side-effectful.

```javascript
// The minifier assumes these are always available:
Math.PI; // side-effect-free
Array.isArray; // side-effect-free
Array.prototype.indexOf; // side-effect-free
globalThis.Math.PI; // side-effect-free
globalThis.customThing; // kept (may be a getter)
console; // side-effect-free to access (calling methods may still have side effects)
Map.prototype.size; // kept (brand-checked getter throws TypeError)
```

### No side effects from `typeof` on a global identifier

The minifier assumes that `typeof name` has no side effects even when `name` is an unknown global. If the global is a getter, removing an unused `typeof` expression can skip the getter call.

```javascript
Object.defineProperty(globalThis, "customThing", {
  get() {
    console.log("read");
  },
});

typeof customThing; // removed
typeof globalThis.customThing; // keeps the property read
```

### No side effects from accessing to a global variable named `arguments`

Accessing a global variable named `arguments` does not have a side effect. We intend to change this assumption to optional in the future.

```javascript
// The minifier assumes this never happens:
console.log(arguments); // ReferenceError: arguments is not defined
```

### Property writes to provably-unused local bindings are effect-free

In full-minify mode, a plain `=` write to a property of a local binding is
dropped when the binding is provably unused: it holds a fresh value (object /
array / function / class literal with no getters, setters, or `__proto__`), is
not exported, and every reference to it is itself a property-write target
(terser parity — `function A() {} A.from = () => {};` is removed entirely).

This assumes `Object.prototype` / `Function.prototype` / `Array.prototype`
properties are not setters with side effects that such writes would trigger (the
same class of assumption as the `property_write_side_effects: false` tree-shaking
option, but applied only to this narrow provably-unused case). This is the only
unsoundness in this optimization.

Writes that would themselves throw a strict-mode `TypeError` or have an
observable value-domain effect are kept via a kind-aware key denylist: the
non-writable own `name` / `length` and the `caller` / `arguments` poison of a
function or class, a class's non-writable `prototype`, an instance-private
brand-check write (`o.#x = 1`), and an `Array` `length` write (which can throw a
`RangeError` or run a `valueOf` coercion). A plain function's `prototype` is
writable, so `f.prototype = {...}` still drops.

Writes are NOT dropped when any other operation on the binding could observe
them: compound / logical assignments and updates (`o.x += 1` reads the
property), chained writes (`a.b.c = 1` reads `a.b`), `delete` of a nested
member, or writes through `__proto__` / non-literal computed keys (which may
install setters).

```javascript
// The minifier assumes this never happens:
Object.defineProperty(Object.prototype, "x", {
  set() {
    console.log("side effect!");
  },
});
var o = {};
o.x = 1; // dropped — would have logged
```

### `Function.prototype.toString` is not relied on

Code does not depend on [`Function.prototype.toString()`](https://tc39.es/ecma262/multipage/fundamental-objects.html#sec-function.prototype.tostring) returning specific source text. Minification renames variables and parameters, simplifies expressions (`true` → `!0`), restructures statements (fusing with the comma operator, converting `while` to `for`), removes whitespace, and may eliminate function bodies entirely (e.g. IIFE inlining). All of these change the string returned by `.toString()`.

```javascript
const serialize = (fn) => fn.toString();
serialize((x) => {
  return x * 2;
}); // Relied on to contain "return"
```

## Optional Assumptions

### Property names selected for mangling are not accessed dynamically

When property-name mangling is enabled, code does not access selected properties through an
arbitrary runtime string. Quoted syntax is handled per occurrence: it remains unchanged unless
`mangle_quoted` is enabled, while an unquoted occurrence of the same spelling may be renamed.
No-substitution template keys follow the same quoted rule; interpolated templates are not
rewritten.

```javascript
obj._field; // eligible when `include` matches
obj["_field"]; // kept unless quoted mangling is enabled
obj[`_field`]; // also kept unless quoted mangling is enabled
obj[keyFromNetwork]; // cannot be updated safely
```

Use `exclude`, `reserved`, or a `false` cache entry for public/reflected names. Properties owned by
unminified code, imported module namespaces, globals, DOM objects, or other host APIs must also be
excluded or reserved. A leading `/* @__KEY__ */` or `/* #__KEY__ */` annotation marks a string or
no-substitution template as a property name. Numeric spellings, `__proto__`, `constructor`, and
`prototype` are never mangled.

Property mangling does not inspect source strings evaluated by direct `eval` or the `Function`
constructor, and it does not bail out inside a `with` statement. Matching names reached through
these dynamic mechanisms must be excluded or reserved explicitly.

Property rewriting runs before compression. Computed keys that compression later materializes,
such as `['f' + 'oo_']`, are not revisited and can diverge from an eligible `obj.foo_` occurrence.
Exclude or reserve property names that are constructed this way.

### No Reliance on Function or Class Names

Code does not depend on function or class names being preserved by default.
In the Rust API, set `CompressOptions::keep_names` and, when identifier mangling
is enabled, `MangleOptions::keep_names` for the names you need to preserve.
When both stages are enabled in the Node.js API, configure both options:

- `compress.keepNames` takes an object with Boolean `function` and `class` fields.
- `mangle.keepNames` takes a Boolean (for both kinds of names) or an object with
  Boolean `function` and `class` fields.

For example, to preserve both function and class names during compression and
identifier mangling:

```javascript
const options = {
  compress: { keepNames: { function: true, class: true } },
  mangle: { keepNames: true },
};
```

```javascript
// The minifier assumes this never happens:
function myFunc() {}
if (myFunc.name !== "myFunc") throw Error();
```

## Configuration

Optional assumptions can be configured in the minifier options if your code requires different behavior.

```rust
// Selected fields; see src/options.rs for the complete definitions.
pub struct CompressOptions {
    // Control optimization behavior
    pub drop_console: bool,
    pub drop_debugger: bool,
    pub join_vars: bool,
    pub sequences: bool,
    pub unused: CompressOptionsUnused,
    pub keep_names: CompressOptionsKeepNames,

    // Tree-shaking options affect side effect analysis
    pub treeshake: TreeShakeOptions,
}

pub struct TreeShakeOptions {
    // Whether property reads have side effects
    pub property_read_side_effects: PropertyReadSideEffects,
    // Whether property writes have side effects
    pub property_write_side_effects: bool,
    // Whether accessing unknown globals has side effects
    pub unknown_global_side_effects: bool,
    // Respect pure annotations like /* @__PURE__ */
    pub annotations: bool,
}
```

## Validation

To ensure your code works with these assumptions:

1. **Test thoroughly**: Run your test suite on minified code
2. **Check idempotency**: `cargo coverage minifier` checks selected test262 and Babel cases
3. **Check runtime behavior**: `cargo coverage runtime` executes eligible test262 cases with Node.js
4. **Try real-world code**: Test with your actual application
5. **Report issues**: If valid code breaks, file an issue

## When Assumptions Don't Hold

If your code violates these assumptions, you may:

1. Refactor code to follow standard patterns
2. Disable specific optimizations
3. Use a different minifier configuration
4. Report the issue for consideration
