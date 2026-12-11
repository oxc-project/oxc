// oxlint-disable no-await-in-loop -- Verify shards sequentially to bound disk reads.
import { once } from "node:events";
import { createReadStream, createWriteStream } from "node:fs";
import { readFile, stat } from "node:fs/promises";
import { join } from "node:path";
import { pipeline } from "node:stream/promises";
import { pathToFileURL } from "node:url";
import { createGunzip, createGzip } from "node:zlib";
import type { Gzip } from "node:zlib";
import { sha256 } from "./utils.ts";

export type SourceLang = "js" | "jsx" | "ts" | "tsx" | "dts";
export type SourceType = "module" | "script" | "commonjs" | "unambiguous";

export interface CorpusRecordOptions {
  lang: SourceLang;
  sourceType: SourceType;
}

export interface CorpusRecord {
  suite: string;
  filename: string;
  code: string;
  options: CorpusRecordOptions;
  minify?: string | null;
  hasTransformDiagnostics?: boolean;
  bundleIndex?: number;
}

export interface CorpusShard {
  file: string;
  records: number;
  bytes: number;
  sha256: string;
}

export interface CorpusRepository {
  repository: string;
  path: string;
  revision: string;
  files: number;
  installationError?: string;
}

export interface CorpusPreparation {
  javascript: number;
  transformed: number;
  diagnostics: number;
  declarations: number;
  bundles: number;
}

export interface CorpusManifest {
  version: 2;
  oxcRevision: string;
  repositories: CorpusRepository[];
  counts: Record<string, number>;
  extensions: Record<string, number>;
  preparation: CorpusPreparation;
  shards: CorpusShard[];
}

export type PrepareTransformSync = (
  filename: string,
  code: string,
  options: CorpusRecordOptions & { target: string },
) => { code: string; errors: unknown[] };

const validLangs: ReadonlySet<string> = new Set<SourceLang>(["js", "jsx", "ts", "tsx", "dts"]);
const validSourceTypes: ReadonlySet<string> = new Set<SourceType>([
  "module",
  "script",
  "commonjs",
  "unambiguous",
]);

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isCorpusRecord(value: unknown): value is CorpusRecord {
  if (!isRecord(value)) return false;
  const { code, filename, options, hasTransformDiagnostics, bundleIndex, minify } = value;
  if (typeof code !== "string" || typeof filename !== "string" || !isRecord(options)) {
    return false;
  }
  if (
    typeof options.lang !== "string"
    || !validLangs.has(options.lang)
    || typeof options.sourceType !== "string"
    || !validSourceTypes.has(options.sourceType)
  ) {
    return false;
  }
  if (hasTransformDiagnostics !== undefined && typeof hasTransformDiagnostics !== "boolean") {
    return false;
  }
  if (minify !== undefined && minify !== null && typeof minify !== "string") {
    return false;
  }
  if (
    bundleIndex !== undefined
    && (!Number.isSafeInteger(bundleIndex)
      || (bundleIndex as number) < 0
      || options.lang !== "js"
      || minify === null)
  ) {
    return false;
  }
  return true;
}

function hasMultipleSources(map: unknown, mapUrl: URL): boolean {
  const maps: unknown[] = [map];
  let firstSource: string | undefined;
  while (maps.length) {
    const current = maps.pop();
    if (!isRecord(current) || current.version !== 3) continue;
    if (Array.isArray(current.sources)) {
      const root = current.sourceRoot;
      const sourceBase =
        typeof root === "string" && root
          ? (URL.parse(root.endsWith("/") ? root : root + "/", mapUrl) ?? mapUrl)
          : mapUrl;
      for (const source of current.sources) {
        if (typeof source !== "string") continue;
        const path = URL.parse(source, sourceBase)?.href ?? source;
        if (firstSource !== undefined && firstSource !== path) return true;
        firstSource = path;
      }
    }
    if (Array.isArray(current.sections)) {
      for (const section of current.sections) {
        if (isRecord(section)) maps.push(section.map);
      }
    }
  }
  return false;
}

export async function isBundle(filename: string, size: number, mapPath?: string): Promise<boolean> {
  if (!/\.[cm]?js$/i.test(filename) || /[.-]min\.[cm]?js$/i.test(filename)) return false;
  if (/[.-](?:bundle|chunk)\.[cm]?js$/i.test(filename)) return true;
  // Most per-file maps belong to small transpiled modules. Inspect maps for
  // larger artifacts where combining the input files affects the workload.
  if (!mapPath || size < 16 * 1024) return false;
  try {
    return hasMultipleSources(JSON.parse(await readFile(mapPath, "utf8")), pathToFileURL(mapPath));
  } catch {
    // A map is only a hint about the input. Keep usable JavaScript even if
    // its map cannot be read.
    return false;
  }
}

// Split on LF bytes so JSON strings, Unicode line separators, and UTF-8 sequences
// remain intact across stream chunks.
export async function* jsonRecords(input: AsyncIterable<Buffer>): AsyncGenerator<unknown> {
  let pieces: Buffer[] = [];
  for await (const chunk of input) {
    let start = 0,
      end: number;
    while ((end = chunk.indexOf(10, start)) !== -1) {
      pieces.push(chunk.subarray(start, end));
      yield JSON.parse(Buffer.concat(pieces).toString("utf8")) as unknown;
      pieces = [];
      start = end + 1;
    }
    if (start < chunk.length) pieces.push(chunk.subarray(start));
  }
  if (pieces.length) yield JSON.parse(Buffer.concat(pieces).toString("utf8")) as unknown;
}

export class CorpusWriter {
  directory: string;
  shardBytes: number;
  shards: CorpusShard[] = [];
  counts: Record<string, number> = {};
  preparation: CorpusPreparation = {
    javascript: 0,
    transformed: 0,
    diagnostics: 0,
    declarations: 0,
    bundles: 0,
  };
  bytes = 0;
  records = 0;
  private stream: Gzip | undefined;
  private filename: string | undefined;
  private finished: Promise<void> | undefined;

  constructor(directory: string, shardBytes = 64 * 1024 * 1024) {
    this.directory = directory;
    this.shardBytes = shardBytes;
  }

  async closeShard(): Promise<void> {
    if (!this.stream || !this.filename || !this.finished) return;
    this.stream.end();
    await this.finished;
    const path = join(this.directory, this.filename);
    this.shards.push({
      file: this.filename,
      records: this.records,
      bytes: (await stat(path)).size,
      sha256: await sha256(path),
    });
    this.stream = undefined;
  }

  async add(
    record: CorpusRecord,
    transformSync: PrepareTransformSync,
    bundle = false,
  ): Promise<void> {
    const { lang } = record.options;
    const result = transformSync(record.filename, record.code, {
      ...record.options,
      target: "esnext",
    });
    if (result.errors.length || lang === "dts" || !result.code.trim()) {
      record.minify = null;
      record.hasTransformDiagnostics = result.errors.length > 0;
      this.preparation[record.hasTransformDiagnostics ? "diagnostics" : "declarations"]++;
    } else if (lang !== "js") {
      record.minify = result.code;
      this.preparation.transformed++;
    } else {
      this.preparation.javascript++;
    }
    if (bundle && record.minify !== null) record.bundleIndex = this.preparation.bundles++;
    const line = JSON.stringify(record) + "\n";
    const bytes = Buffer.byteLength(line);
    if (this.stream && this.bytes + bytes > this.shardBytes) await this.closeShard();
    if (!this.stream) {
      this.filename = `shard-${String(this.shards.length).padStart(4, "0")}.jsonl.gz`;
      this.stream = createGzip();
      this.finished = pipeline(this.stream, createWriteStream(join(this.directory, this.filename)));
      this.finished.catch(() => {});
      this.bytes = 0;
      this.records = 0;
    }
    if (!this.stream.write(line)) await once(this.stream, "drain");
    this.bytes += bytes;
    this.records++;
    this.counts[record.suite] = (this.counts[record.suite] ?? 0) + 1;
  }
}

export async function verifyCorpus(directory: string, revision?: string): Promise<CorpusManifest> {
  const manifest = JSON.parse(
    await readFile(join(directory, "manifest.json"), "utf8"),
  ) as Partial<CorpusManifest>;
  if (
    manifest.version !== 2
    || !manifest.shards?.length
    || !manifest.repositories?.length
    || !manifest.counts
    || !manifest.preparation
    || typeof manifest.oxcRevision !== "string"
  ) {
    throw new Error("Invalid or empty PGO corpus manifest");
  }
  if (revision && manifest.oxcRevision !== revision) {
    throw new Error("PGO corpus belongs to a different Oxc revision");
  }
  const { counts } = manifest;
  if (
    Object.keys(counts).length !== manifest.repositories.length
    || manifest.repositories.some((repo) => !(repo.files > 0) || counts[repo.path] !== repo.files)
  ) {
    throw new Error("PGO corpus does not match its repositories");
  }
  const seen = new Set<string>();
  for (const shard of manifest.shards) {
    if (
      !/^shard-\d+\.jsonl\.gz$/.test(shard.file)
      || seen.has(shard.file)
      || !(shard.records > 0)
    ) {
      throw new Error("Invalid PGO corpus shard");
    }
    seen.add(shard.file);
    const path = join(directory, shard.file);
    if ((await stat(path)).size !== shard.bytes || (await sha256(path)) !== shard.sha256) {
      throw new Error(`PGO corpus checksum mismatch: ${shard.file}`);
    }
  }
  const total = manifest.shards.reduce((sum, shard) => sum + shard.records, 0);
  if (
    total !== Object.values(counts).reduce((sum, count) => sum + count, 0)
    || total !== Object.values(manifest.extensions ?? {}).reduce((sum, count) => sum + count, 0)
  ) {
    throw new Error("PGO corpus record counts do not match");
  }
  return manifest as CorpusManifest;
}

export async function* readShard(
  directory: string,
  shard: CorpusShard,
): AsyncGenerator<CorpusRecord> {
  const input = createReadStream(join(directory, shard.file));
  const unzip = createGunzip();
  const completed = pipeline(input, unzip);
  completed.catch(() => {});
  let count = 0;
  try {
    for await (const record of jsonRecords(unzip)) {
      if (!isCorpusRecord(record)) {
        throw new Error(`Invalid corpus record in ${shard.file}`);
      }
      count++;
      yield record;
    }
    await completed;
    if (count !== shard.records) throw new Error(`PGO shard record count mismatch: ${shard.file}`);
  } finally {
    input.destroy();
    unzip.destroy();
  }
}
