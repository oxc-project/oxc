// oxlint-disable no-console, no-await-in-loop -- Complete native calls before reusing their input and profile buffers.
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { isMainThread } from "node:worker_threads";
import { readShard } from "./corpus.ts";
import type { CorpusManifest, CorpusRecord, SourceLang } from "./corpus.ts";
import { getErrorMessage, largeStackWorker, root } from "./utils.ts";

export type PackageName = "parser" | "transform" | "minify";

export interface TrainResult {
  processed: number;
  skipped: number;
  diagnostics: number;
  downlevelSkipped: number;
  workloads: Record<string, number>;
}

interface ParserWorkloadOptions {
  experimentalRawTransfer?: boolean;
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

interface Workload<Options> {
  name: string;
  languages?: readonly SourceLang[];
  options: Options;
}

type ParserWorkload = Workload<ParserWorkloadOptions>;
type TransformWorkload = Workload<TransformWorkloadOptions>;
type MinifyWorkload = Workload<MinifyWorkloadOptions>;
type AnyWorkload = ParserWorkload | TransformWorkload | MinifyWorkload;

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

interface MinifyBinding {
  minify: (filename: string, code: string, options: MinifyWorkloadOptions) => Promise<MinifyOutput>;
  minifySync: (filename: string, code: string, options: MinifyWorkloadOptions) => MinifyOutput;
}

type Binding = ParserBinding | TransformBinding | MinifyBinding;

const parserJson: ParserWorkload = { name: "json", options: {} };
const transformDefault: TransformWorkload = { name: "default", options: {} };
const transformSourcemap: TransformWorkload = { name: "sourcemap", options: { sourcemap: true } };
const jsxLanguages: readonly SourceLang[] = ["jsx", "tsx"];
const typescriptLanguages: readonly SourceLang[] = ["ts", "tsx"];
const minifyTarget: MinifyWorkloadOptions = {
  compress: { target: "es2019" },
  mangle: { keepNames: true },
};
const schedules: {
  parser: ParserWorkload[];
  transform: TransformWorkload[];
  minify: MinifyWorkload[];
} = {
  parser: [
    parserJson,
    { name: "raw", options: { experimentalRawTransfer: true } },
    parserJson,
    { name: "json-ranges", options: { range: true, preserveParens: false } },
    parserJson,
    parserJson,
    { name: "json-ts-ast", languages: ["js", "jsx"], options: { astType: "ts" } },
    { name: "raw-semantic", options: { experimentalRawTransfer: true, showSemanticErrors: true } },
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

function isPackageName(value: string | undefined): value is PackageName {
  return value === "parser" || value === "transform" || value === "minify";
}

async function trainRecord(
  name: PackageName,
  binding: Binding,
  record: CorpusRecord,
  workload: AnyWorkload,
  asynchronous: boolean,
  smoke = false,
): Promise<{ workload: string; diagnostics: boolean; downlevelSkipped: boolean }> {
  const { filename, code, options } = record;
  if (workload.languages && !workload.languages.includes(options.lang)) {
    workload = name === "parser" ? parserJson : transformSourcemap;
  }
  let result: ParserOutput | TransformOutput | MinifyOutput;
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
        parseOptions.experimentalRawTransfer
        || parseOptions.experimentalLazy
        || getErrorMessage(error) !== "Failed to convert rust `String` into napi `string`"
      ) {
        throw error;
      }
      // Node-API reports an AST that exceeds V8's string limit as a failed
      // conversion. Raw transfer avoids creating the JSON string.
      result = await parse(filename, code, { ...parseOptions, experimentalRawTransfer: true });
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
    || (name !== "parser" && typeof (result as TransformOutput | MinifyOutput).code !== "string")
  ) {
    throw new Error(`Invalid ${name} result for ${workload.name}`);
  }
  if (smoke && !result.errors.length && name !== "parser") {
    const codeResult = result as TransformOutput;
    const { sourcemap } = workload.options as { sourcemap?: boolean };
    if (sourcemap && !codeResult.map) {
      throw new Error(`Missing ${name} source map for ${workload.name}`);
    }
    if (
      workload.name === "declarations-with-js"
      && (!codeResult.code || !codeResult.declaration || !codeResult.declarationMap)
    ) {
      throw new Error("Missing combined declaration output or source map");
    }
    if (workload.name === "jsx-preserve" && !codeResult.code.includes("<span>")) {
      throw new Error("Missing preserved JSX");
    }
    if (workload.name === "bundle-readable" && !codeResult.code.includes("@license")) {
      throw new Error("Missing inline license comment");
    }
    if (workload.name === "bundle-ascii" && codeResult.code.includes("é")) {
      throw new Error("Expected ASCII code");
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
  const schedule = schedules[name];
  // Loading the precise .node first prevents a loader fallback from disguising a
  // broken instrumented library as a successful WASM training run.
  createRequire(import.meta.url)(library);
  process.env.NAPI_RS_NATIVE_LIBRARY_PATH = library;
  process.env.NAPI_RS_FORCE_WASI = "false";
  const entry = name === "parser" ? "napi/parser/src-js/index.js" : `napi/${name}/index.js`;
  const binding = (await import(pathToFileURL(join(root, entry)).href)) as Binding;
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
    if (name === "minify" && record.minify === null) {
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

if (isMainThread) {
  await largeStackWorker(new URL("./train.ts", import.meta.url), { argv: process.argv.slice(2) });
} else {
  await runBinding();
}
