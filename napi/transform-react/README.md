# Oxc Transform React

Native Node.js bindings for Oxc's React transform pipeline. It combines:

- Oxc's experimental Rust port of [React Compiler]
- TypeScript syntax removal
- JSX transformation with automatic and classic runtimes
- React Fast Refresh
- These transforms can also be run individually

React Compiler runs first, then Oxc removes TypeScript syntax and applies the
configured JSX and Fast Refresh transforms.

> This package and Oxc's React Compiler port are experimental. Review generated
> output before using it in production.

## Usage

```javascript
import { transformSync } from "oxc-transform-react";

const result = transformSync(
  "Component.tsx",
  `
    export function Component({ name }: { name: string }) {
      return <div>Hello {name}</div>;
    }
  `,
);

if (result.fatal) {
  console.error(result.errors);
} else {
  console.log(result.code);
}
```

React Compiler is enabled by default with a React 19 target, and JSX uses the
automatic runtime. Enable React Fast Refresh with `jsx.refresh`. The filename
determines whether the input is parsed as JavaScript, JSX, TypeScript, or TSX.

## API

```typescript
transformSync(
  filename: string,
  sourceText: string,
  options?: TransformOptions,
): TransformResult;

transform(
  filename: string,
  sourceText: string,
  options?: TransformOptions,
): Promise<TransformResult>;
```

The asynchronous `transform` runs on a worker-pool thread. It is useful when
processing files concurrently, but can be slower for a single small file.

`TransformResult` contains `code`, an optional source `map`, `errors`, and a
`fatal` flag. Fatal diagnostics appear in `errors` without producing code.
`reactCompiler.diagnostics` selects checks and their effect on optimization.
`panicThreshold` controls when a finding aborts the transform. Check `fatal`
to see whether the transform aborted.

## Options

All options are optional. Defaults in the tables below apply when a property is
omitted.

### Transform options

| Option          | Type                                | Default                | Description                                                                                             |
| --------------- | ----------------------------------- | ---------------------- | ------------------------------------------------------------------------------------------------------- |
| `lang`          | `string`                            | Inferred from filename | Parse as `"js"`, `"jsx"`, `"ts"`, `"tsx"`, or `"dts"`.                                                  |
| `sourceType`    | `string`                            | Inferred               | Parse as `"script"`, `"module"`, `"commonjs"`, or `"unambiguous"`.                                      |
| `sourcemap`     | `boolean`                           | `false`                | Generate a source map in `result.map`.                                                                  |
| `jsx`           | `"preserve"` or `JsxOptions`        | Automatic runtime      | Configure the JSX transform. Set to `"preserve"` to leave JSX syntax in the output.                     |
| `reactCompiler` | `boolean` or `ReactCompilerOptions` | `true`                 | Configure React Compiler. Set to `false` to disable it or `true` to enable it with the default options. |

### JSX options

| Option             | Type                               | Default                 | Description                                                                                    |
| ------------------ | ---------------------------------- | ----------------------- | ---------------------------------------------------------------------------------------------- |
| `runtime`          | `"classic"` or `"automatic"`       | `"automatic"`           | Select the JSX runtime. The automatic runtime imports JSX factories; the classic one does not. |
| `development`      | `boolean`                          | `false`                 | Emit development information such as `__source` and `__self`.                                  |
| `throwIfNamespace` | `boolean`                          | `true`                  | Report an error for XML namespace syntax such as `<svg:path>`.                                 |
| `pure`             | `boolean`                          | `true`                  | Add pure annotations to JSX and top-level React calls for tree shaking.                        |
| `importSource`     | `string`                           | `"react"`               | Set the package imported by the automatic runtime.                                             |
| `pragma`           | `string`                           | `"React.createElement"` | Set the JSX factory used by the classic runtime.                                               |
| `pragmaFrag`       | `string`                           | `"React.Fragment"`      | Set the JSX fragment used by the classic runtime.                                              |
| `refresh`          | `boolean` or `ReactRefreshOptions` | `false`                 | Enable React Fast Refresh, optionally with custom identifiers and signature output.            |

`refresh: true` uses these defaults:

| Option               | Type      | Default          | Description                                              |
| -------------------- | --------- | ---------------- | -------------------------------------------------------- |
| `refreshReg`         | `string`  | `"$RefreshReg$"` | Set the Refresh registration identifier.                 |
| `refreshSig`         | `string`  | `"$RefreshSig$"` | Set the Refresh signature identifier.                    |
| `emitFullSignatures` | `boolean` | `false`          | Emit readable hook signatures instead of compact hashes. |

### React Compiler options

| Option                      | Type                                  | Default                   | Description                                                                                                                                     |
| --------------------------- | ------------------------------------- | ------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `compilationMode`           | `string`                              | `"infer"`                 | Select which functions to compile: `"infer"`, `"syntax"`, `"annotation"`, or `"all"`.                                                           |
| `diagnostics`               | category-to-policy map                | Unset                     | Select policies for all React Compiler diagnostics.                                                                                             |
| `panicThreshold`            | `string`                              | `"none"`                  | `"critical_errors"` aborts on bailouts. `"all_errors"` aborts on errors and bailouts.                                                           |
| `reportDiagnostics`         | `boolean`                             | `false`                   | Deprecated. Include recoverable React Compiler diagnostics in `result.errors` while still emitting code. Fatal diagnostics are always reported. |
| `reportCompilationOutcomes` | `boolean`                             | `false`                   | Include a per-function React Compiler decision in `result.compilationOutcomes`.                                                                 |
| `target`                    | `string` or `ReactCompilerMetaTarget` | `"19"`                    | Target React `"17"`, `"18"`, `"19"`, or a Meta-internal runtime.                                                                                |
| `gating`                    | `ReactCompilerGating`                 | Unset                     | Emit compiled and original functions behind an imported feature flag.                                                                           |
| `dynamicGating`             | `ReactCompilerDynamicGating`          | Unset                     | Resolve flags in `"use memo if(...)"` directives from an imported module. A directive takes precedence over `gating`.                           |
| `noEmit`                    | `boolean`                             | `false`                   | Request lint mode without applying React Compiler output. Deprecated; use `outputMode: "lint"`.                                                 |
| `outputMode`                | `string`                              | `"client"`                | Select `"client"`, `"ssr"`, or `"lint"` React Compiler output.                                                                                  |
| `eslintSuppressionRules`    | `string[]`                            | React Hooks rules         | ESLint or Oxlint rule names whose matching suppression comments opt a function out.                                                             |
| `flowSuppressions`          | `boolean`                             | `true`                    | Treat `$FlowFixMe...`, `$FlowExpectedError`, or `$FlowIssue` tags immediately followed by `[react-rule` as compiler opt-outs.                   |
| `ignoreUseNoForget`         | `boolean`                             | `false`                   | Compile functions carrying `"use no memo"` or `"use no forget"`.                                                                                |
| `customOptOutDirectives`    | `string[]`                            | Unset                     | Add directive strings that opt a function or module out of compilation.                                                                         |
| `sources`                   | `string[]`                            | All except `node_modules` | Only run React Compiler when the filename contains one of the provided strings. Providing this option replaces the default filter.              |
| `environment`               | `ReactCompilerEnvironmentOptions`     | Compiler defaults         | Override compiler feature flags and validation settings.                                                                                        |

ESLint suppressions apply only when memo dependency validation is disabled
(`diagnostics.MemoDependencies: "ignore"` or the equivalent legacy switch).
The default rules are `react-hooks/exhaustive-deps` and `react-hooks/rules-of-hooks`.
Pass `eslintSuppressionRules: []` to ignore all such comments.

Despite its upstream-compatible name, `eslintSuppressionRules` recognizes both
ESLint and Oxlint comments: `eslint-disable`, `eslint-disable-next-line`,
`eslint-enable`, `oxlint-disable`, `oxlint-disable-next-line`, and
`oxlint-enable`.

`outputMode: "ssr"` takes precedence over `noEmit`. Otherwise, `noEmit: true`
forces lint output, including when `outputMode: "client"` is set. Lint output
suppresses only React Compiler rewrites; the downstream Oxc transform still
removes TypeScript syntax and applies the configured JSX transform. Use
`diagnostics` to configure lint findings, or `reportDiagnostics: true` with
the legacy options.

With `reportCompilationOutcomes: true`, each outcome includes the original function's UTF-16
range. Outcomes indicate an emitted rewrite, a diagnostic bailout, a skip with a reason, a
directive opt-out, or lint-only analysis. Compiled functions can use zero memo slots.

The object-valued target and gating options have these shapes:

```typescript
interface ReactCompilerMetaTarget {
  kind: "donotuse_meta_internal";
  runtimeModule?: string; // Defaults to "react".
}

interface ReactCompilerGating {
  source: string;
  importSpecifierName: string;
}

interface ReactCompilerDynamicGating {
  source: string;
}
```

### Diagnostic policies

Use `reactCompiler.diagnostics` to choose what happens when an enabled check
reports a finding. For example, a build can reject a synchronous state update in an
effect while letting the compiler optimize the component and check its siblings.

```ts
const result = transformSync(filename, source, {
  reactCompiler: {
    diagnostics: { EffectSetState: "error" },
  },
});
const hasErrors = result.errors.some((d) => d.severity === "Error");
if (result.fatal || hasErrors) {
  throw new Error(result.errors.map((d) => d.message).join("\n"));
}
```

| Policy    | Behavior                                                                |
| --------- | ----------------------------------------------------------------------- |
| `ignore`  | Skip the check and omit its findings.                                   |
| `warn`    | Report a warning and allow optimization.                                |
| `error`   | Report an error and allow optimization.                                 |
| `bailout` | Report an error and skip optimization of the affected function or file. |

At the default threshold, both `error` and `bailout` let file compilation
continue. Check `result.errors` even when the transform returns code.

Omitting `diagnostics` uses the legacy validation switches. Supplying it, even as
`{}`, keeps the compiler's default checks and bailout behavior for categories
without an override.

| Categories                                                                                                                                                       | Default      | Accepted policies |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------ | ----------------- |
| `EffectSetState`, `EffectDerivationsOfState`, `EffectExhaustiveDependencies`, `ErrorBoundaries`, `StaticComponents`, `VoidUseMemo`, `Purity`, `CapitalizedCalls` | `ignore`     | All four          |
| `MemoDependencies`, `PreserveManualMemo`, `Refs`, `RenderSetState`                                                                                               | `bailout`    | All four          |
| `Config`                                                                                                                                                         | Always fatal | Not configurable  |
| All remaining categories, including `Hooks`                                                                                                                      | `bailout`    | `bailout`         |

With `diagnostics`, a capitalized-call allowlist alone does not enable the check. `Purity` also
controls diagnostics for impure effects declared by function signatures.
Async components and their nested callbacks are exempt from all `Purity`
checks, even with an `error` policy. Async hooks retain the configured policy.

Unknown categories, unknown policies and policies below the minimum are
configuration errors. Non-ignored checks run in emitting and lint modes and
report their findings in `result.errors`. An honored function opt-out suppresses
escalation. With `ignoreUseNoForget: true`, a function's opt-out directive has
no effect on escalation.
A fatal error discards the file's rewrites and stops analysis of subsequent functions.

SSR optimization removes effects before validation. Set-state-in-effect and
derived-state checks cannot report findings in those removed effects.

`reportDiagnostics` and the boolean validation switches
marked deprecated in the TypeScript declarations are ignored across all
categories when `diagnostics` is supplied. To migrate, set a policy for each
optional check you want to run and use `error` for categories that should fail
the transform. Required checks run even if a legacy switch disables them.

Without `diagnostics`, disabling a required check is a configuration error.

`panicThreshold` applies to the levels resolved from `diagnostics` or the
legacy switches. `"none"` disables escalation. `"critical_errors"` aborts
on `bailout`. `"all_errors"` aborts on `error` or `bailout`. Warnings never abort
the file, and ignored checks stay disabled. Invalid configuration always aborts
the file, regardless of the threshold or function opt-out.

All findings collected before a pass
stops are considered, so an earlier error can still fail the transform.
A diagnostic's note describes its impact when it prevents optimization or
aborts compilation.

The following environment options tune active checks.

- `validateNoDerivedComputationsInEffectsExp` selects the experimental analysis
  for `EffectDerivationsOfState`. The default is the stable analysis.
- `validateExhaustiveEffectDependencies` can restrict the check to
  `"missing-only"` or `"extra-only"`. Otherwise it checks both, even with `"off"`.
- `validateNoCapitalizedCalls` lists names exempt from the check.

### React Compiler environment options

The defaults below apply when `diagnostics` is omitted.

| Option                                          | Type       | Default     | Description                                                                                                     |
| ----------------------------------------------- | ---------- | ----------- | --------------------------------------------------------------------------------------------------------------- |
| `customMacros`                                  | `string[]` | Unset       | Name macro-like functions whose calls and operands must stay together during compilation.                       |
| `enableResetCacheOnSourceFileChanges`           | `boolean`  | Unsupported | Accepted for upstream option compatibility but currently has no effect.                                         |
| `enablePreserveExistingMemoizationGuarantees`   | `boolean`  | `true`      | Use existing `useMemo` and `useCallback` information to preserve referential-equality behavior.                 |
| `validatePreserveExistingMemoizationGuarantees` | `boolean`  | `true`      | Validate that compilation preserves existing manual memoization guarantees.                                     |
| `validateExhaustiveMemoizationDependencies`     | `boolean`  | `true`      | Validate that manual memoization dependency arrays are exhaustive.                                              |
| `validateExhaustiveEffectDependencies`          | `string`   | `"off"`     | Validate effect dependencies with `"off"`, `"all"`, `"missing-only"`, or `"extra-only"`.                        |
| `enableOptionalDependencies`                    | `boolean`  | Unsupported | Accepted for upstream option compatibility but currently has no effect.                                         |
| `enableNameAnonymousFunctions`                  | `boolean`  | `false`     | Give generated or outlined anonymous functions inferred names.                                                  |
| `validateHooksUsage`                            | `boolean`  | `true`      | Validate that components partially satisfy the Rules of Hooks.                                                  |
| `validateRefAccessDuringRender`                 | `boolean`  | `true`      | Validate that ref values are not accessed during render.                                                        |
| `validateNoSetStateInRender`                    | `boolean`  | `true`      | Validate that state setters are not called unconditionally during render.                                       |
| `enableUseKeyedState`                           | `boolean`  | `false`     | Recommend keyed state when reporting render-time state resets.                                                  |
| `validateNoSetStateInEffects`                   | `boolean`  | `false`     | Warn when an effect calls a state setter synchronously.                                                         |
| `validateNoDerivedComputationsInEffects`        | `boolean`  | `false`     | Validate that effects are not used to calculate data that can be derived during render.                         |
| `validateNoDerivedComputationsInEffectsExp`     | `boolean`  | `false`     | Use the experimental check to warn about state derived in effects.                                              |
| `validateNoJsxInTryStatements`                  | `boolean`  | `false`     | Warn about JSX created inside a `try` block.                                                                    |
| `validateStaticComponents`                      | `boolean`  | `false`     | Warn about components created during render.                                                                    |
| `validateNoCapitalizedCalls`                    | `string[]` | Unset       | Validate capitalized function calls. The array adds allowed names; `[]` enables validation without extra names. |
| `validateBlocklistedImports`                    | `string[]` | Unset       | Bail out files that import any listed module.                                                                   |
| `validateSourceLocations`                       | `boolean`  | Unsupported | Accepted for upstream option compatibility but currently has no effect.                                         |
| `validateNoImpureFunctionsInRender`             | `boolean`  | `false`     | Validate against impure function calls during render.                                                           |
| `validateNoFreezingKnownMutableFunctions`       | `boolean`  | Unsupported | Accepted for upstream option compatibility, but validation currently runs regardless of its value.              |
| `enableAssumeHooksFollowRulesOfReact`           | `boolean`  | `true`      | Assume hook arguments and return values may be memoized and are therefore frozen.                               |
| `enableTransitivelyFreezeFunctionExpressions`   | `boolean`  | `true`      | Treat values captured by functions passed to React as transitively frozen.                                      |
| `enableFunctionOutlining`                       | `boolean`  | `true`      | Outline anonymous functions that do not capture local variables.                                                |
| `enableJsxOutlining`                            | `boolean`  | `false`     | Outline nested JSX into separately memoizable components.                                                       |
| `assertValidMutableRanges`                      | `boolean`  | Unsupported | Accepted for upstream option compatibility but currently has no effect.                                         |
| `enableCustomTypeDefinitionForReanimated`       | `boolean`  | `false`     | Use React Native Reanimated-aware type definitions.                                                             |
| `enableTreatRefLikeIdentifiersAsRefs`           | `boolean`  | `true`      | Treat `ref`-like identifiers with a `current` property as React refs.                                           |
| `enableTreatSetIdentifiersAsStateSetters`       | `boolean`  | `false`     | Treat called identifiers whose names begin with `set` as state setters.                                         |
| `validateNoVoidUseMemo`                         | `boolean`  | `false`     | Validate that `useMemo` callbacks return a value.                                                               |
| `enableAllowSetStateFromRefsInEffects`          | `boolean`  | `true`      | Allow recognized ref-based state-setting patterns in effects.                                                   |
| `enableVerboseNoSetStateInEffect`               | `boolean`  | `false`     | Emit more detailed diagnostics for state setters called in effects.                                             |
| `enableForest`                                  | `boolean`  | `false`     | Enable the experimental Forest reactive-scope optimization mode.                                                |

The default React 19 target imports `react/compiler-runtime`. Targets 17 and 18
import `react-compiler-runtime`, which must be available to the generated code.

Callback-valued options such as `logger`, function-valued `sources`, and type
provider callbacks are not supported by the native binding. `sources` accepts
an array of filename substrings instead.

## Notes

- TypeScript support removes syntax only. It does not type-check or emit
  declarations.
- `jsx.refresh` emits Fast Refresh registration and signature instrumentation.
  The bundler or development server must provide the Refresh runtime and HMR
  integration.
- The transform stages are independent. `reactCompiler: false` still removes
  TypeScript and transforms JSX, while `jsx: "preserve"` retains JSX without
  disabling React Compiler. Recoverable compiler bail-outs still run the
  downstream TypeScript and JSX transforms.

See [`index.d.ts`] for the generated TypeScript declarations and the [Oxc JSX
documentation] for more JSX examples.

[React Compiler]: https://react.dev/learn/react-compiler
[`index.d.ts`]: https://github.com/oxc-project/oxc/blob/main/napi/transform-react/index.d.ts
[Oxc JSX documentation]: https://oxc.rs/docs/guide/usage/transformer/jsx
