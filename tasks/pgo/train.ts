// oxlint-disable no-console, no-await-in-loop -- Complete native calls before reusing their input and profile buffers.
import { spawn } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { isMainThread } from "node:worker_threads";
import { readShard } from "./corpus.ts";
import type {
  CorpusManifest,
  CorpusRecord,
  CorpusRecordOptions,
  CorpusShard,
  SourceLang,
} from "./corpus.ts";
import { getErrorMessage, largeStackWorker, root } from "./utils.ts";

export type PackageName = "parser" | "transform" | "minify" | "transform-react" | "oxlint";

export interface TrainResult {
  processed: number;
  skipped: number;
  diagnostics: number;
  downlevelSkipped: number;
  workloads: Record<string, number>;
}

interface ParserWorkloadOptions {
  rawTransfer?: boolean;
  experimentalLazy?: boolean;
  range?: boolean;
  preserveParens?: boolean;
  astType?: "js" | "ts";
  showSemanticErrors?: boolean;
}

interface TransformWorkloadOptions {
  target?: string;
  sourcemap?: boolean;
  jsx?: "preserve" | { development?: boolean };
  typescript?: {
    declaration?: { stripInternal?: boolean };
    onlyRemoveTypeImports?: boolean;
  };
}

interface TransformReactWorkloadOptions {
  sourcemap?: boolean;
  jsx?: "preserve" | { development?: boolean; refresh?: boolean };
  reactCompiler?: {
    compilationMode?: "infer" | "syntax" | "annotation" | "all";
    target?: "17" | "18" | "19";
    outputMode?: "client" | "ssr" | "lint";
    reportDiagnostics?: boolean;
    reportCompilationOutcomes?: boolean;
    gating?: { source: string; importSpecifierName: string };
    sources?: string[];
  };
}

interface MinifyWorkloadOptions {
  module?: boolean;
  compress?: boolean | { target?: string };
  mangle?: boolean | { keepNames?: boolean };
  codegen?: {
    removeWhitespace?: boolean;
    asciiOnly?: boolean;
    legalComments?: string;
  };
  sourcemap?: boolean;
}

interface OxlintWorkload {
  name: string;
  config: Record<string, unknown>;
  format: "default" | "json";
  silent?: boolean;
  fix?: boolean;
}

interface Workload<Options> {
  name: string;
  languages?: readonly SourceLang[];
  options: Options;
}

type ParserWorkload = Workload<ParserWorkloadOptions>;
type TransformWorkload = Workload<TransformWorkloadOptions>;
type TransformReactWorkload = Workload<TransformReactWorkloadOptions>;
type MinifyWorkload = Workload<MinifyWorkloadOptions>;
type AnyWorkload = ParserWorkload | TransformWorkload | TransformReactWorkload | MinifyWorkload;

interface ParserOutput {
  program: { type: string };
  errors: unknown[];
}

interface TransformOutput {
  code: string;
  map?: unknown;
  declaration?: string;
  declarationMap?: unknown;
  errors: unknown[];
}

interface TransformReactOutput {
  fatal: boolean;
  code: string;
  map?: unknown;
  errors: unknown[];
  compilationOutcomes?: Array<{ kind: string }>;
}

interface MinifyOutput {
  code: string;
  map?: unknown;
  errors: unknown[];
}

interface ParserBinding {
  parse: (
    filename: string,
    code: string,
    options: Record<string, unknown>,
  ) => Promise<ParserOutput>;
  parseSync: (filename: string, code: string, options: Record<string, unknown>) => ParserOutput;
}

interface TransformBinding {
  transform: (
    filename: string,
    code: string,
    options: Record<string, unknown>,
  ) => Promise<TransformOutput>;
  transformSync: (
    filename: string,
    code: string,
    options: Record<string, unknown>,
  ) => TransformOutput;
  isolatedDeclaration: (
    filename: string,
    code: string,
    options: Record<string, unknown>,
  ) => Promise<TransformOutput>;
  isolatedDeclarationSync: (
    filename: string,
    code: string,
    options: Record<string, unknown>,
  ) => TransformOutput;
}

interface TransformReactBinding {
  transform: (
    filename: string,
    code: string,
    options: Record<string, unknown>,
  ) => Promise<TransformReactOutput>;
  transformSync: (
    filename: string,
    code: string,
    options: Record<string, unknown>,
  ) => TransformReactOutput;
}

interface MinifyBinding {
  minify: (filename: string, code: string, options: MinifyWorkloadOptions) => Promise<MinifyOutput>;
  minifySync: (filename: string, code: string, options: MinifyWorkloadOptions) => MinifyOutput;
}

interface OxlintBinding {
  lint: (
    args: string[],
    loadPlugin: (...args: unknown[]) => Promise<string>,
    setupRuleConfigs: (options: string) => string | null,
    lintFile: (...args: unknown[]) => string | null,
    createWorkspace: (workspace: string) => Promise<undefined>,
    destroyWorkspace: (workspace: string) => undefined,
    loadJsConfigs: (paths: string[]) => Promise<string>,
  ) => Promise<boolean>;
}

interface OxlintJsonOutput {
  diagnostics: Array<{ code?: string; message?: string }>;
  number_of_files: number;
}

type Binding = ParserBinding | TransformBinding | TransformReactBinding | MinifyBinding;

const entries: Record<PackageName, string> = {
  parser: "napi/parser/src-js/index.js",
  transform: "napi/transform/index.js",
  minify: "napi/minify/index.js",
  "transform-react": "napi/transform-react/index.js",
  oxlint: "apps/oxlint/src-js/bindings.js",
};

const parserJson: ParserWorkload = { name: "json", options: {} };
const transformDefault: TransformWorkload = { name: "default", options: {} };
const transformSourcemap: TransformWorkload = { name: "sourcemap", options: { sourcemap: true } };
// Corpus paths include collected dependencies under `node_modules/`. Override
// the default `node_modules` exclusion so React libraries train the compiler too.
const reactCompilerAllSources = { sources: [""] };
const transformReactDefault: TransformReactWorkload = {
  name: "default",
  options: { reactCompiler: reactCompilerAllSources },
};
const transformReactSourcemap: TransformReactWorkload = {
  name: "sourcemap",
  options: { sourcemap: true, reactCompiler: reactCompilerAllSources },
};
const jsxLanguages: readonly SourceLang[] = ["jsx", "tsx"];
const typescriptLanguages: readonly SourceLang[] = ["ts", "tsx"];
const minifyTarget: MinifyWorkloadOptions = {
  compress: { target: "es2019" },
  mangle: { keepNames: true },
};
const oxlintReactDefault: OxlintWorkload = {
  name: "react-default",
  config: {
    plugins: ["react", "typescript", "unicorn", "oxc"],
    categories: { correctness: "warn" },
  },
  format: "default",
  silent: true,
};
const oxlintSchedule: OxlintWorkload[] = [
  oxlintReactDefault,
  {
    name: "default",
    config: {
      categories: { correctness: "warn" },
    },
    format: "default",
  },
  oxlintReactDefault,
  {
    name: "react-json",
    config: {
      plugins: ["react", "react-perf", "jsx-a11y", "import", "typescript", "unicorn", "oxc"],
      categories: { correctness: "warn", perf: "warn" },
    },
    format: "json",
  },
  oxlintReactDefault,
  {
    name: "react-full",
    config: {
      plugins: ["react", "typescript", "unicorn", "oxc"],
      categories: { correctness: "warn", suspicious: "warn", perf: "warn" },
      rules: {
        "react/todo": "warn",
        "react/invariant": "warn",
        "react/syntax": "warn",
        "react/unsupported-syntax": "warn",
        "react/rule-suppression": "warn",
      },
    },
    format: "default",
    silent: true,
  },
  oxlintReactDefault,
  {
    name: "all-plugins-fix",
    config: {
      plugins: ["react", "typescript", "unicorn", "oxc", "import", "jsdoc", "promise", "node"],
      categories: { correctness: "warn", suspicious: "warn", perf: "warn" },
    },
    format: "default",
    silent: true,
    fix: true,
  },
];
const schedules: {
  parser: ParserWorkload[];
  transform: TransformWorkload[];
  minify: MinifyWorkload[];
  "transform-react": TransformReactWorkload[];
} = {
  parser: [
    parserJson,
    { name: "raw", options: { rawTransfer: true } },
    parserJson,
    { name: "json-ranges", options: { range: true, preserveParens: false } },
    parserJson,
    parserJson,
    { name: "json-ts-ast", languages: ["js", "jsx"], options: { astType: "ts" } },
    { name: "raw-semantic", options: { rawTransfer: true, showSemanticErrors: true } },
  ],
  transform: [
    transformSourcemap,
    transformDefault,
    { name: "browser", options: { target: "es2020", sourcemap: true } },
    transformSourcemap,
    { name: "legacy", options: { target: "es2015" } },
    { name: "declarations", languages: typescriptLanguages, options: { sourcemap: true } },
    transformSourcemap,
    {
      name: "jsx-development",
      languages: jsxLanguages,
      options: { jsx: { development: true }, sourcemap: true },
    },
    { name: "jsx-preserve", languages: jsxLanguages, options: { jsx: "preserve" } },
    {
      name: "declarations-with-js",
      languages: typescriptLanguages,
      options: { typescript: { declaration: { stripInternal: true } }, sourcemap: true },
    },
    {
      name: "explicit-type-imports",
      languages: typescriptLanguages,
      options: { typescript: { onlyRemoveTypeImports: true } },
    },
  ],
  minify: [
    { name: "default", options: {} },
    { name: "sourcemap", options: { sourcemap: true } },
    { name: "compress-target", options: minifyTarget },
  ],
  "transform-react": [
    transformReactSourcemap,
    transformReactDefault,
    transformReactSourcemap,
    {
      name: "jsx-development",
      languages: jsxLanguages,
      options: {
        sourcemap: true,
        jsx: { development: true, refresh: true },
        reactCompiler: reactCompilerAllSources,
      },
    },
    {
      name: "jsx-preserve",
      languages: jsxLanguages,
      options: { jsx: "preserve", reactCompiler: reactCompilerAllSources },
    },
    {
      name: "diagnostics-outcomes",
      options: {
        sourcemap: true,
        reactCompiler: {
          ...reactCompilerAllSources,
          reportDiagnostics: true,
          reportCompilationOutcomes: true,
        },
      },
    },
    {
      name: "target-18",
      options: { reactCompiler: { ...reactCompilerAllSources, target: "18" } },
    },
    {
      name: "lint",
      options: {
        reactCompiler: {
          ...reactCompilerAllSources,
          outputMode: "lint",
          reportDiagnostics: true,
        },
      },
    },
    {
      name: "gating",
      options: {
        reactCompiler: {
          ...reactCompilerAllSources,
          gating: { source: "feature-flags", importSpecifierName: "isCompilerEnabled" },
        },
      },
    },
    {
      name: "compilation-all",
      options: {
        sourcemap: true,
        reactCompiler: { ...reactCompilerAllSources, compilationMode: "all" },
      },
    },
  ],
};
const bundleSchedule: MinifyWorkload[] = [
  {
    name: "bundle-minify",
    options: { ...minifyTarget, codegen: { legalComments: "eof" }, sourcemap: true },
  },
  {
    name: "bundle-readable",
    options: {
      compress: false,
      mangle: false,
      codegen: { removeWhitespace: false, legalComments: "inline" },
      sourcemap: true,
    },
  },
  {
    name: "bundle-ascii",
    options: {
      compress: { target: "es2015" },
      codegen: { asciiOnly: true, legalComments: "inline" },
      sourcemap: true,
    },
  },
];

// Bound materialized batch sizes so JSON output and temp disk usage stay small on large shards.
const oxlintBatchLimit = 1000;
const oxlintMinStackBytes = String(64 * 1024 * 1024);

function isPackageName(value: string | undefined): value is PackageName {
  return (
    value === "parser"
    || value === "transform"
    || value === "minify"
    || value === "transform-react"
    || value === "oxlint"
  );
}

function oxlintExtension({ lang, sourceType }: CorpusRecordOptions): string {
  if (lang === "tsx") return ".tsx";
  if (lang === "jsx") return ".jsx";
  if (lang === "dts") {
    return sourceType === "commonjs" ? ".d.cts" : sourceType === "module" ? ".d.mts" : ".d.ts";
  }
  if (lang === "ts") {
    return sourceType === "commonjs" ? ".cts" : sourceType === "module" ? ".mts" : ".ts";
  }
  return sourceType === "commonjs" ? ".cjs" : sourceType === "module" ? ".mjs" : ".js";
}

function unexpectedOxlintCallback(name: string): never {
  throw new Error(`Unexpected oxlint JS callback during PGO training: ${name}`);
}

async function runOxlintExec(): Promise<void> {
  const [library, ...args] = process.argv.slice(3);
  if (!library) throw new Error("Missing oxlint native binding path");
  createRequire(import.meta.url)(library);
  process.env.NAPI_RS_NATIVE_LIBRARY_PATH = library;
  process.env.NAPI_RS_FORCE_WASI = "false";
  const binding = (await import(pathToFileURL(join(root, entries.oxlint)).href)) as OxlintBinding;
  await binding.lint(
    args,
    () =>
      Promise.reject(new Error("Unexpected oxlint JS callback during PGO training: loadPlugin")),
    () => unexpectedOxlintCallback("setupRuleConfigs"),
    () => unexpectedOxlintCallback("lintFile"),
    () => Promise.resolve(undefined),
    () => undefined,
    () =>
      Promise.reject(new Error("Unexpected oxlint JS callback during PGO training: loadJsConfigs")),
  );
}

async function runOxlint(
  library: string,
  args: readonly string[],
  format: "default" | "json",
): Promise<{ files: number; diagnostics: number; json?: OxlintJsonOutput }> {
  const env: NodeJS.ProcessEnv = {
    ...process.env,
    RUST_MIN_STACK: oxlintMinStackBytes,
    NO_COLOR: "1",
  };
  delete env.FORCE_COLOR;
  delete env.CLICOLOR_FORCE;
  const child = spawn(
    process.execPath,
    [join(root, "tasks/pgo/train.ts"), "oxlint-exec", library, ...args],
    {
      cwd: root,
      env,
      stdio: ["ignore", "pipe", "inherit"],
    },
  );
  const chunks: Buffer[] = [];
  let tail = "";
  child.stdout.on("data", (chunk: Buffer) => {
    if (format === "json") {
      chunks.push(chunk);
    } else {
      tail = (tail + chunk.toString("utf8")).slice(-8192);
    }
  });
  await new Promise<void>((resolvePromise, reject) => {
    child.on("error", reject);
    child.on("close", (code, signal) => {
      if (code === 0) resolvePromise();
      else reject(new Error(`oxlint training process failed (${signal ?? code})`));
    });
  });
  if (format === "json") {
    const raw = Buffer.concat(chunks).toString("utf8").trim();
    const parsed = JSON.parse(raw) as Partial<OxlintJsonOutput>;
    if (typeof parsed.number_of_files !== "number" || !Array.isArray(parsed.diagnostics)) {
      throw new Error(`Invalid oxlint JSON output: ${raw.slice(0, 200)}`);
    }
    return {
      files: parsed.number_of_files,
      diagnostics: parsed.diagnostics.length,
      json: parsed as OxlintJsonOutput,
    };
  }
  const filesMatch = /Finished in .+ on (\d+) files?/.exec(tail);
  const countsMatch = /Found (\d+) warnings? and (\d+) errors?\./.exec(tail);
  if (!filesMatch || !countsMatch) {
    throw new Error(`Invalid oxlint output summary: ${tail.trim().slice(-400)}`);
  }
  return {
    files: Number(filesMatch[1]),
    diagnostics: Number(countsMatch[1]) + Number(countsMatch[2]),
  };
}

function oxlintArgs(workload: OxlintWorkload, configPath: string, targetPath: string): string[] {
  const args = ["--config", configPath, "--no-ignore", "--format", workload.format];
  if (workload.silent) args.push("--silent");
  if (workload.fix) args.push("--fix");
  args.push(targetPath);
  return args;
}

async function runOxlintSmoke(library: string): Promise<void> {
  const tempDir = await mkdtemp(join(tmpdir(), "oxc-pgo-oxlint-smoke-"));
  try {
    const cleanSource = `import { useState } from "react";
export function Counter({ step }: { step: number }) {
  const [count, setCount] = useState(0);
  return <button type="button" onClick={() => setCount(count + step)}>{count}</button>;
}
`;
    const invalidSource = `import { useState } from "react";
export function BadCounter() {
  const [count, setCount] = useState(0);
  debugger;
  setCount(count + 1);
  try {
    return <div>{count}</div>;
  } finally {
    void count;
  }
}
`;
    const cleanPath = join(tempDir, "clean.tsx");
    await writeFile(cleanPath, cleanSource);
    const defaultConfigPath = join(tempDir, "react-default.json");
    await writeFile(defaultConfigPath, JSON.stringify(oxlintReactDefault.config));
    const cleanResult = await runOxlint(
      library,
      oxlintArgs(oxlintReactDefault, defaultConfigPath, cleanPath),
      oxlintReactDefault.format,
    );
    if (cleanResult.files !== 1 || cleanResult.diagnostics !== 0) {
      throw new Error(
        `oxlint: clean smoke test expected 1 file and 0 diagnostics, got ${cleanResult.files} files and ${cleanResult.diagnostics} diagnostics`,
      );
    }

    for (const workload of new Set(oxlintSchedule)) {
      const workloadDir = join(tempDir, workload.name);
      await mkdir(workloadDir, { recursive: true });
      await writeFile(join(workloadDir, "clean.tsx"), cleanSource);
      await writeFile(join(workloadDir, "invalid.tsx"), invalidSource);
      const configPath = join(tempDir, `${workload.name}.json`);
      await writeFile(configPath, JSON.stringify(workload.config));
      const result = await runOxlint(
        library,
        oxlintArgs(workload, configPath, workloadDir),
        workload.format,
      );
      if (result.files !== 2) {
        throw new Error(`oxlint: smoke test ${workload.name} linted ${result.files}/2 files`);
      }
      if (result.diagnostics === 0) {
        throw new Error(`oxlint: smoke test ${workload.name} reported 0 diagnostics`);
      }
      if (
        workload.name === "react-json"
        && !result.json?.diagnostics.some((diag) => diag.code?.includes("set-state-in-render"))
      ) {
        throw new Error("oxlint: smoke test react-json missed react/set-state-in-render");
      }
    }
  } finally {
    await rm(tempDir, { force: true, recursive: true });
  }
}

async function runOxlintShard(
  library: string,
  directory: string,
  shard: CorpusShard,
  start: number,
): Promise<TrainResult> {
  const tempDir = await mkdtemp(join(tmpdir(), "oxc-pgo-oxlint-"));
  try {
    const uniqueWorkloads = [...new Set(oxlintSchedule)];
    const configPaths = new Map<string, string>();
    const pending = new Map<string, { workload: OxlintWorkload; dir: string; count: number }>();
    for (const workload of uniqueWorkloads) {
      const configPath = join(tempDir, `${workload.name}.json`);
      await writeFile(configPath, JSON.stringify(workload.config));
      configPaths.set(workload.name, configPath);
      const dir = join(tempDir, workload.name);
      await mkdir(dir, { recursive: true });
      pending.set(workload.name, { workload, dir, count: 0 });
    }

    let processed = 0,
      skipped = 0,
      diagnostics = 0;
    const workloads: Record<string, number> = {};

    async function flushBatch(entry: {
      workload: OxlintWorkload;
      dir: string;
      count: number;
    }): Promise<void> {
      if (entry.count === 0) return;
      const configPath = configPaths.get(entry.workload.name);
      if (!configPath) throw new Error(`Missing config for ${entry.workload.name}`);
      const result = await runOxlint(
        library,
        oxlintArgs(entry.workload, configPath, entry.dir),
        entry.workload.format,
      );
      if (result.files !== entry.count) {
        throw new Error(
          `oxlint: ${entry.workload.name} linted ${result.files} of ${entry.count} files`,
        );
      }
      processed += result.files;
      diagnostics += result.diagnostics;
      workloads[entry.workload.name] = (workloads[entry.workload.name] ?? 0) + result.files;
      await rm(entry.dir, { force: true, recursive: true });
      await mkdir(entry.dir, { recursive: true });
      entry.count = 0;
    }

    let seen = 0;
    for await (const record of readShard(directory, shard)) {
      const index = start + seen;
      seen++;
      if (/[._-]min\.[cm]?js$/i.test(record.filename)) {
        skipped++;
        continue;
      }
      const workload = oxlintSchedule[index % oxlintSchedule.length];
      const entry = pending.get(workload.name);
      if (!entry) throw new Error(`Missing batch entry for ${workload.name}`);
      await writeFile(join(entry.dir, `f${index}${oxlintExtension(record.options)}`), record.code);
      entry.count++;
      if (entry.count >= oxlintBatchLimit) {
        await flushBatch(entry);
      }
    }
    for (const entry of pending.values()) {
      await flushBatch(entry);
    }
    return { processed, skipped, diagnostics, downlevelSkipped: 0, workloads };
  } finally {
    await rm(tempDir, { force: true, recursive: true });
  }
}

async function trainRecord(
  name: Exclude<PackageName, "oxlint">,
  binding: Binding,
  record: CorpusRecord,
  workload: AnyWorkload,
  asynchronous: boolean,
  smoke = false,
): Promise<{ workload: string; diagnostics: boolean; downlevelSkipped: boolean }> {
  const { filename, code, options } = record;
  if (workload.languages && !workload.languages.includes(options.lang)) {
    workload =
      name === "parser"
        ? parserJson
        : name === "transform-react"
          ? transformReactSourcemap
          : transformSourcemap;
  }
  let result: ParserOutput | TransformOutput | TransformReactOutput | MinifyOutput;
  let downlevelSkipped = false;
  if (name === "parser") {
    const parserBinding = binding as ParserBinding;
    const parserWorkload = workload as ParserWorkload;
    const parse = asynchronous ? parserBinding.parse : parserBinding.parseSync;
    const parseOptions = { ...options, ...parserWorkload.options };
    try {
      result = await parse(filename, code, parseOptions);
    } catch (error) {
      if (
        parseOptions.rawTransfer
        || parseOptions.experimentalLazy
        || getErrorMessage(error) !== "Failed to convert rust `String` into napi `string`"
      ) {
        throw error;
      }
      // Node-API reports an AST that exceeds V8's string limit as a failed
      // conversion. Raw transfer avoids creating the JSON string.
      result = await parse(filename, code, { ...parseOptions, rawTransfer: true });
      workload = { ...parserWorkload, name: "raw-json-overflow" };
    }
    // The default wrapper already takes the serialized AST from Rust. Only
    // materialize the JSON AST in the smoke test, since V8 isn't instrumented.
    if (smoke && !result.errors.length && result.program.type !== "Program") {
      throw new Error("Invalid parser AST");
    }
  } else if (name === "transform") {
    const transformBinding = binding as TransformBinding;
    let transformWorkload = workload as TransformWorkload;
    // Preparation already ran ordinary transform. Only send inputs that
    // passed it to declaration emit, which assumes a well-formed AST.
    const hasDiagnostics = record.hasTransformDiagnostics ?? record.minify === null;
    if (
      hasDiagnostics
      && (transformWorkload.name === "declarations"
        || transformWorkload.options.typescript?.declaration)
    ) {
      transformWorkload = transformSourcemap;
    }
    if (transformWorkload.name === "declarations") {
      const emit = asynchronous
        ? transformBinding.isolatedDeclaration
        : transformBinding.isolatedDeclarationSync;
      result = await emit(filename, code, { ...transformWorkload.options });
    } else {
      // Keep private auto-accessors away from targets that can lower class fields.
      if (transformWorkload.options.target && /\baccessor\b/.test(code)) {
        downlevelSkipped = true;
        transformWorkload = transformWorkload.options.sourcemap
          ? transformSourcemap
          : transformDefault;
      }
      const transform = asynchronous ? transformBinding.transform : transformBinding.transformSync;
      result = await transform(filename, code, { ...options, ...transformWorkload.options });
    }
    workload = transformWorkload;
  } else if (name === "transform-react") {
    const transformReactBinding = binding as TransformReactBinding;
    const transformReactWorkload = workload as TransformReactWorkload;
    const transform = asynchronous
      ? transformReactBinding.transform
      : transformReactBinding.transformSync;
    result = await transform(filename, code, { ...options, ...transformReactWorkload.options });
  } else {
    const minifyBinding = binding as MinifyBinding;
    const minifyWorkload = workload as MinifyWorkload;
    // Preserve script/CommonJS versus module parsing after TS and JSX lowering.
    const module = options.sourceType === "module";
    const suffix = module
      ? ".mjs"
      : ["script", "commonjs"].includes(options.sourceType)
        ? ".cjs"
        : ".js";
    const minify = asynchronous ? minifyBinding.minify : minifyBinding.minifySync;
    const minifyOptions = module
      ? { ...minifyWorkload.options, module: true }
      : minifyWorkload.options;
    result = await minify(filename + suffix, record.minify ?? code, minifyOptions);
  }
  if (
    !Array.isArray(result.errors)
    || (name !== "parser"
      && typeof (result as TransformOutput | TransformReactOutput | MinifyOutput).code !== "string")
  ) {
    throw new Error(`Invalid ${name} result for ${workload.name}`);
  }
  if (smoke && !result.errors.length && name !== "parser") {
    const codeResult = result as TransformOutput | TransformReactOutput;
    const { sourcemap } = workload.options as { sourcemap?: boolean };
    if (sourcemap && !codeResult.map) {
      throw new Error(`Missing ${name} source map for ${workload.name}`);
    }
    if (name === "transform-react") {
      const reactResult = result as TransformReactOutput;
      if (reactResult.fatal) {
        throw new Error(`Unexpected fatal transform-react result for ${workload.name}`);
      }
      if (workload.name === "lint") {
        if (reactResult.code.includes("_c(")) {
          throw new Error("Expected lint mode to omit memoization output");
        }
      } else if (!reactResult.code.includes("_c(")) {
        throw new Error(`Missing React Compiler memoization for ${workload.name}`);
      }
      if (workload.name === "target-18" && !reactResult.code.includes("react-compiler-runtime")) {
        throw new Error("Missing React 18 compiler runtime import");
      }
      if (workload.name === "jsx-development" && !reactResult.code.includes("$RefreshReg$")) {
        throw new Error("Missing React Fast Refresh registration");
      }
      if (workload.name === "jsx-preserve" && !reactResult.code.includes("<button")) {
        throw new Error("Missing preserved JSX");
      }
      if (
        workload.name === "diagnostics-outcomes"
        && !reactResult.compilationOutcomes?.some((outcome) => outcome.kind === "compiled")
      ) {
        throw new Error("Missing compiled outcome in diagnostics-outcomes smoke test");
      }
      if (
        workload.name === "gating"
        && (!reactResult.code.includes("feature-flags")
          || !reactResult.code.includes("isCompilerEnabled"))
      ) {
        throw new Error("Missing gating import in transform-react smoke test");
      }
    } else {
      const transformOrMinifyResult = result as TransformOutput;
      if (
        workload.name === "declarations-with-js"
        && (!transformOrMinifyResult.code
          || !transformOrMinifyResult.declaration
          || !transformOrMinifyResult.declarationMap)
      ) {
        throw new Error("Missing combined declaration output or source map");
      }
      if (workload.name === "jsx-preserve" && !transformOrMinifyResult.code.includes("<span>")) {
        throw new Error("Missing preserved JSX");
      }
      if (
        workload.name === "bundle-readable"
        && !transformOrMinifyResult.code.includes("@license")
      ) {
        throw new Error("Missing inline license comment");
      }
      if (workload.name === "bundle-ascii" && transformOrMinifyResult.code.includes("é")) {
        throw new Error("Expected ASCII code");
      }
    }
  }
  return {
    workload: `${workload.name}-${asynchronous ? "async" : "sync"}`,
    diagnostics: result.errors.length > 0,
    downlevelSkipped,
  };
}

async function runBinding(): Promise<void> {
  const [name, library, directory, shardFile, offset = "0"] = process.argv.slice(2);
  if (!isPackageName(name) || !library) {
    throw new Error(`Invalid training arguments: ${process.argv.slice(2).join(" ")}`);
  }
  if (name === "oxlint") {
    if (directory === undefined) {
      await runOxlintSmoke(library);
      return;
    }
    const manifest = JSON.parse(
      await readFile(join(directory, "manifest.json"), "utf8"),
    ) as CorpusManifest;
    const shard = manifest.shards.find((item) => item.file === shardFile);
    if (!shard) throw new Error(`Unknown shard: ${shardFile}`);
    const output = await runOxlintShard(library, directory, shard, Number(offset));
    console.log(JSON.stringify(output));
    return;
  }
  const schedule = schedules[name];
  // Loading the precise .node first prevents a loader fallback from disguising a
  // broken instrumented library as a successful WASM training run.
  createRequire(import.meta.url)(library);
  process.env.NAPI_RS_NATIVE_LIBRARY_PATH = library;
  process.env.NAPI_RS_FORCE_WASI = "false";
  const binding = (await import(pathToFileURL(join(root, entries[name])).href)) as Binding;
  // Without corpus arguments, smoke-test each workload through the public API.
  if (directory === undefined) {
    const record: CorpusRecord =
      name === "parser"
        ? {
            suite: "smoke",
            filename: "smoke.jsx",
            code: "export function Answer() { return <span>{42}</span>; }",
            options: { lang: "jsx", sourceType: "module" },
          }
        : name === "transform-react"
          ? {
              suite: "smoke",
              filename: "smoke.tsx",
              code: `import { useState } from "react";
export function Counter({ step }: { step: number }) {
  const [count, setCount] = useState(0);
  return <button onClick={() => setCount(count + step)}>{count}</button>;
}`,
              options: { lang: "tsx", sourceType: "module" },
            }
          : {
              suite: "smoke",
              filename: "smoke.tsx",
              code: "export function Answer(): JSX.Element { return <span>{42}</span>; }",
              options: { lang: "tsx", sourceType: "module" },
              minify: "/*! @license smoke */\nexport const answer = ({ value: 'é' })?.value;",
            };
    const workloads: AnyWorkload[] =
      name === "minify" ? [...schedule, ...bundleSchedule] : schedule;
    for (const workload of new Set(workloads)) {
      for (const asynchronous of [false, true]) {
        const result = await trainRecord(name, binding, record, workload, asynchronous, true);
        if (result.diagnostics) {
          throw new Error(`${name}: smoke test failed for ${result.workload}`);
        }
      }
    }
    return;
  }
  const manifest = JSON.parse(
    await readFile(join(directory, "manifest.json"), "utf8"),
  ) as CorpusManifest;
  const shard = manifest.shards.find((item) => item.file === shardFile);
  if (!shard) throw new Error(`Unknown shard: ${shardFile}`);
  let processed = 0,
    skipped = 0,
    diagnostics = 0,
    downlevelSkipped = 0;
  const workloads: Record<string, number> = {};
  const start = Number(offset);
  for await (const record of readShard(directory, shard)) {
    const index = start + processed + skipped;
    if (
      (name === "minify" && record.minify === null)
      || (name === "transform-react" && record.options.lang === "dts")
    ) {
      skipped++;
      continue;
    }
    try {
      const code = name === "minify" ? (record.minify ?? record.code) : record.code;
      // Sample independently of the workload schedule. Keep larger inputs on
      // the training worker's stack instead of libuv's fixed-size stacks.
      const asynchronous = index % 7 === 0 && code.length < 16 * 1024;
      const workload: AnyWorkload =
        name === "minify" && record.bundleIndex !== undefined
          ? bundleSchedule[record.bundleIndex % bundleSchedule.length]
          : schedule[index % schedule.length];
      const result = await trainRecord(name, binding, record, workload, asynchronous);
      processed++;
      if (result.diagnostics) diagnostics++;
      if (result.downlevelSkipped) downlevelSkipped++;
      workloads[result.workload] = (workloads[result.workload] ?? 0) + 1;
    } catch (error) {
      throw new Error(`${name}: ${record.filename}`, { cause: error });
    }
  }
  const output: TrainResult = { processed, skipped, diagnostics, downlevelSkipped, workloads };
  console.log(JSON.stringify(output));
}

if (process.argv[2] === "oxlint-exec") {
  await runOxlintExec();
} else if (isMainThread) {
  await largeStackWorker(new URL("./train.ts", import.meta.url), { argv: process.argv.slice(2) });
} else {
  await runBinding();
}
