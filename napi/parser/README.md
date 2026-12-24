# Oxc Parser

See [usage instructions](https://oxc.rs/docs/guide/usage/parser).

## Features

### Supports WASM

See https://stackblitz.com/edit/oxc-parser for usage example.

### ESTree

When parsing JS or JSX files, the AST returned is fully conformant with the
[ESTree standard](https://github.com/estree/estree), the same as produced by
[Acorn](https://npmx.dev/package/acorn).

When parsing TypeScript, the AST conforms to [@typescript-eslint/typescript-estree](https://npmx.dev/package/@typescript-eslint/typescript-estree)'s TS-ESTree format.

If you need all ASTs in the same with-TS-properties format, use the `astType: 'ts'` option.

The only differences between Oxc's AST and ESTree / TS-ESTree are:

- Support for Stage 3 [decorators](https://github.com/tc39/proposal-decorators).
- Support for the Stage 3 ECMA feature [`import source`](https://github.com/tc39/proposal-source-phase-imports).
- Addition of a non-standard `hashbang` field to `Program`.
- An optional `comment` field when `experimentalComments: true` is enabled.
- Non-standard `ParenthesizedExpression` and `TSParenthesizedType` nodes when
  `preserveParens` is enabled (the default). Set `preserveParens: false` to omit them.

That aside, the AST should completely align with Acorn's ESTree AST or TS-ESLint's TS-ESTree.
Any deviation would be considered a bug.

### Attached comments (experimental)

Pass `experimentalComments: true` to `parse` or `parseSync` to keep comments on their owning
nodes. Both JSON and eager raw transfer support this option. Each node has a `comment` field
containing either `null` or three arrays named `leading`, `trailing`, and `dangling`. Annotations such
as `/* @__PURE__ */` appear in `leading` on the node they apply to.
For example, `parseSync("x.js", "f(/*inside*/)", { experimentalComments: true })` puts the
block comment in `program.body[0].expression.comment.dangling`.

Each attached comment carries `precededByNewline` and `followedByNewline` for the breaks
between it and neighboring tokens or comments. The start of the file counts as a line break.
Line comments always set `followedByNewline`, even at the end of the file.
`isLegal` identifies leading legal notices such as `/*!`, `@license`, and `@preserve` comments.

The flat `result.comments` list is unchanged. The hashbang stays on `program.hashbang`.
Without this option, nodes omit the `comment` field.

### Raw transfer

`rawTransfer: true` uses a much faster method to transfer AST from Rust to JS, typically producing
a 3x - 5x speed-up.

By default, the AST is serialized to JSON on Rust side, and deserialized with `JSON.parse` on JS side.

With the `rawTransfer: true` option, Rust writes the AST into a buffer which is shared with JS,
and JS reads the AST directly from that buffer. As well as being much faster, this also avoids V8's
limit on the length of strings, so it can handle huge ASTs which are too large to transfer as JSON.

The AST is the same, whichever method is used to transfer it.

Raw transfer is supported on almost all systems and runtimes, but there are a few exceptions.
Unsupported:

- 32-bit systems (including WASM32).
- Big-endian systems.
- JS runtimes which do not support external `ArrayBuffer`s (e.g. Electron).

Use `rawTransferSupported()` to check if it's supported, before enabling `rawTransfer`:

```js
import { parseSync, rawTransferSupported } from "oxc-parser";

const rawTransfer = rawTransferSupported();
const result = parseSync(filename, code, { rawTransfer });
```

We expect raw transfer to become the default on systems that support it in the near future.
For now it is not enabled by default to gather user feedback.

#### Property order

ESTree and TS-ESTree do not define an order for node properties. `oxc-parser` emits them in this
order:

1. `type`.
2. Node-specific fields in Oxc's defined serialization order. Properties containing child nodes
   have the same relative order as the entries in `visitorKeys[node.type]`.
3. `start`, then `end`.
4. `range`, when the `range` option is enabled.
5. `comment`, when `experimentalComments` is enabled.

`visitorKeys` is an exported map from a node type to the properties containing that node's children,
in traversal order. For example, `visitorKeys.ConditionalExpression` is
`['test', 'consequent', 'alternate']`. This is not alphabetical order: walking `alternate` before
`test` would not match the syntax or evaluation order of a conditional expression.

Fields omitted by the selected `astType` do not change the relative order of the remaining fields.
A generic walker which recursively inspects `Object.keys(node)` therefore visits standard ESTree
children in the same relative order as Oxc's `Visitor` and the exported `visitorKeys`.

### AST Types

[@oxc-project/types](https://npmx.dev/package/@oxc-project/types) can be used. For example:

```typescript
import { Statement } from "@oxc-project/types";
```

### Visitor

An AST visitor is provided. See example below.

This package also exports visitor keys which can be used with any other ESTree walker.

```js
import { visitorKeys } from "oxc-parser";
```

### Fast Mode

By default, Oxc parser does not produce semantic errors where symbols and scopes are needed.

To enable semantic errors, apply the option `showSemanticErrors: true`.

For example,

```js
let foo;
let foo;
```

Does not produce any errors when `showSemanticErrors` is `false`, which is the default behavior.

Fast mode is best suited for parser plugins, where other parts of your build pipeline has already checked for errors.

Please note that turning off fast mode incurs a small performance overhead.

### Returns ESM information.

It is likely that you are writing a parser plugin that requires ESM information.

To avoid walking the AST again, Oxc Parser returns ESM information directly.

This information can be used to rewrite import and exports with the help of [`magic-string`](https://npmx.dev/package/magic-string),
without any AST manipulations.

```ts
export interface EcmaScriptModule {
  /**
   * Has ESM syntax.
   *
   * i.e. `import` and `export` statements, and `import.meta`.
   *
   * Dynamic imports `import('foo')` are ignored since they can be used in non-ESM files.
   */
  hasModuleSyntax: boolean;
  /** Import statements */
  staticImports: Array<StaticImport>;
  /** Export statements */
  staticExports: Array<StaticExport>;
  /** Dynamic import expressions */
  dynamicImports: Array<DynamicImport>;
  /** Span positions of `import.meta` */
  importMetas: Array<Span>;
}
```

## API

### Functions

```typescript
// Synchronous parsing
parseSync(filename: string, sourceText: string, options?: ParserOptions): ParseResult

// Asynchronous parsing
parse(filename: string, sourceText: string, options?: ParserOptions): Promise<ParseResult>

// Check if raw transfer is supported on this platform (see "Raw transfer" above)
rawTransferSupported(): boolean
```

Prefer `parseSync` for most workloads. `parse` moves Rust parsing to a worker-pool thread,
but AST deserialization still runs synchronously on the calling thread and usually accounts
for most of the work. To parse multiple files in parallel, use `parseSync` in worker threads.

### Example

```javascript
import { parseSync, Visitor } from "oxc-parser";

const code = "const url: String = /* 🤨 */ import.meta.url;";

// File extension is used to determine which dialect to parse source as.
const filename = "test.tsx";

const result = parseSync(filename, code);
// Or use async version: const result = await parse(filename, code);

// An array of errors, if any.
console.log(result.errors);

// AST and comments.
console.log(result.program, result.comments);

// ESM information - imports, exports, `import.meta`s.
console.log(result.module);

// Visit the AST
const visitations = [];

const visitor = new Visitor({
  VariableDeclaration(decl) {
    visitations.push(`enter ${decl.kind}`);
  },
  "VariableDeclaration:exit"(decl) {
    visitations.push(`exit ${decl.kind}`);
  },
  Identifier(ident) {
    visitations.push(ident.name);
  },
});

visitor.visit(result.program);

// Logs: [ 'enter const', 'url', 'String', 'import', 'meta', 'url', 'exit const' ]
console.log(visitations);
```

### Options

All options are optional.

- `lang`: `'js'` | `'jsx'` | `'ts'` | `'tsx'` | `'dts'`. Set language of source. If omitted, language is deduced from file extension.
- `sourceType`: `'script'` | `'module'` | `'commonjs'` | `'unambiguous'`. Override the module kind. When both `sourceType` and `lang` are omitted, `.mjs` / `.mts` use module mode, `.cjs` / `.cts` use CommonJS mode, and `.js` / `.jsx` / `.ts` / `.tsx` use unambiguous mode. An explicit `lang` uses unambiguous mode, except `'dts'`, which uses module mode. An explicit `sourceType` takes precedence.
- `astType`: `'js'` | `'ts'`. Set to `'ts'` if you want ASTs of plain JS/JSX files to contain TypeScript-specific properties.
- `range`: `true` | `false`. If `true`, AST nodes contain a `range` field. Defaults to `false`.
- `preserveParens`: `true` | `false`. If `true`, parenthesized expressions are represented by (non-standard) `ParenthesizedExpression` and `TSParenthesizedType` AST nodes. Defaults to `true`.
- `showSemanticErrors`: `true` | `false`. If `true`, check file for semantic errors which parser does not otherwise emit e.g. `let x; let x;`. Has a small performance cost. Defaults to `false`.
- `rawTransfer`: `true` | `false`. If `true`, transfer the AST from Rust to JS via raw transfer, instead of via JSON. Much faster, but not supported on all platforms - see [Raw transfer](#raw-transfer). Defaults to `false`.
