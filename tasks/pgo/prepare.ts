// oxlint-disable no-console, no-await-in-loop -- Install and collect one repository at a time to bound disk usage.
import { copyFile, mkdir, mkdtemp, readdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { basename, extname, join } from "node:path";
import { workerData } from "node:worker_threads";
import { CorpusWriter, isBundle, verifyCorpus } from "./corpus.ts";
import type { CorpusRepository, PrepareTransformSync, SourceLang, SourceType } from "./corpus.ts";
import { getErrorMessage, git, root, run } from "./utils.ts";

interface MatrixEntry {
  repository: string;
  path: string;
  ref?: string;
}

interface MonitorRepo {
  name: string;
  repo: string;
  sha: string;
}

const sourceTypes: Record<string, SourceType> = {
  ".cjs": "commonjs",
  ".cts": "commonjs",
  ".mjs": "module",
  ".mts": "module",
};

const encodings: Record<string, string> = {
  fffe: "utf-16le",
  feff: "utf-16be",
};

const { directory, sources } = workerData as { directory: string; sources?: string[] };
// Keep checkouts outside Oxc's pnpm workspace so package managers use their own config.
const temporary = await mkdtemp(join(tmpdir(), "oxc-pgo-"));
const writer = new CorpusWriter(directory);
const repositories: CorpusRepository[] = [];
const extensions: Record<string, number> = {};
const json = async <T>(path: string): Promise<T> => JSON.parse(await readFile(path, "utf8")) as T;

function language(filename: string): SourceLang {
  if (/\.d\.[cm]?ts$/i.test(filename)) return "dts";
  if (/\.tsx$/i.test(filename)) return "tsx";
  if (/\.[cm]?ts$/i.test(filename)) return "ts";
  return /\.jsx$/i.test(filename) ? "jsx" : "js";
}

async function clone(repository: string, checkout: string, ref?: string): Promise<void> {
  await rm(checkout, { force: true, recursive: true });
  const url = `https://github.com/${repository}.git`;
  await run("git", ["clone", "--depth=1", "--no-tags", url, checkout]);
  if (ref) {
    await git(checkout, ["fetch", "--depth=1", "origin", ref]);
    await git(checkout, ["checkout", "--detach", "FETCH_HEAD"]);
  }
}

async function install(checkout: string): Promise<void> {
  const files = await readdir(checkout);
  if (!files.includes("package.json")) return;
  const { packageManager } = await json<{ packageManager?: string }>(
    join(checkout, "package.json"),
  );
  const manager =
    packageManager?.split("@")[0]
    ?? (files.includes("pnpm-lock.yaml")
      ? "pnpm"
      : files.includes("yarn.lock")
        ? "yarn"
        : files.some((file) => /^bun.lockb?$/.test(file))
          ? "bun"
          : "npm");
  const args =
    manager === "bun" ? [packageManager ?? "bun", "install"] : ["corepack", manager, "install"];
  const modernYarn =
    manager === "yarn"
    && (files.includes(".yarnrc.yml")
      || Boolean(packageManager && !packageManager.startsWith("yarn@1.")));
  args.push(modernYarn ? "--mode=skip-build" : "--ignore-scripts");
  if (manager === "pnpm" && !files.includes("pnpm-workspace.yaml")) args.push("--ignore-workspace");
  await run("npx", ["--yes", "--prefix", temporary, ...args], {
    cwd: checkout,
    env: {
      ...process.env,
      NODE_ENV: "development",
      COREPACK_ENABLE_DOWNLOAD_PROMPT: "0",
      npm_config_engine_strict: "false",
      YARN_ENABLE_SCRIPTS: "false",
      YARN_ENABLE_IMMUTABLE_INSTALLS: "false",
      YARN_NODE_LINKER: "node-modules",
    },
  });
}

async function collect(checkout: string, suite: string, prefix = ""): Promise<void> {
  const entries = await readdir(join(checkout, prefix), { withFileTypes: true });
  const maps = new Set(
    entries
      .filter((entry) => entry.isFile() && entry.name.endsWith(".map"))
      .map((entry) => entry.name),
  );
  for (const entry of entries) {
    const filename = join(prefix, entry.name);
    if (entry.isDirectory() && entry.name !== ".git") {
      await collect(checkout, suite, filename);
    } else if (entry.isFile() && /\.(?:[cm]?[jt]s|[jt]sx)$/i.test(filename)) {
      const extension = extname(filename).toLowerCase();
      const sourceType = sourceTypes[extension] ?? "unambiguous";
      const bytes = await readFile(join(checkout, filename));
      const map = `${entry.name}.map`;
      const bundle = await isBundle(
        entry.name,
        bytes.length,
        maps.has(map) ? join(checkout, prefix, map) : undefined,
      );
      const encoding = encodings[bytes.subarray(0, 2).toString("hex")] ?? "utf-8";
      await writer.add(
        {
          suite,
          filename: `${suite}/${filename}`,
          code: new TextDecoder(encoding).decode(bytes),
          options: { lang: language(filename), sourceType },
        },
        transformSync,
        bundle,
      );
      extensions[extension] = (extensions[extension] ?? 0) + 1;
    }
  }
}

async function prepare(repository: string, path: string, checkout: string): Promise<void> {
  console.log(`Preparing ${repository}`);
  let installationError: string | undefined;
  try {
    await install(checkout);
  } catch (error) {
    installationError = getErrorMessage(error);
    console.warn(`Dependency installation failed for ${repository}: ${installationError}`);
  }
  await collect(checkout, path);
  const files = writer.counts[path];
  if (!files) throw new Error(`No JS/TS sources in ${repository}`);
  repositories.push({
    repository,
    path,
    revision: await git(checkout, ["rev-parse", "HEAD"]),
    files,
    installationError,
  });
  console.log(`${repository}: collected ${files} files`);
}

async function prepareLocal(
  sourceDir: string,
  repository: string,
  path: string,
  fallbackRevision: string,
): Promise<void> {
  if (!(await stat(sourceDir)).isDirectory()) {
    throw new Error(`PGO source is not a directory: ${sourceDir}`);
  }
  console.log(`Collecting ${repository} (${sourceDir})`);
  await collect(sourceDir, path);
  const files = writer.counts[path];
  if (!files) throw new Error(`No JS/TS sources in ${sourceDir}`);
  let revision = fallbackRevision;
  try {
    revision = await git(sourceDir, ["rev-parse", "HEAD"]);
  } catch {
    // Non-git local directories inherit the Oxc revision.
  }
  repositories.push({ repository, path, revision, files });
  console.log(`${repository}: collected ${files} files`);
}

await mkdir(directory, { recursive: true });
// A failed preparation must not leave an old manifest that looks usable.
await rm(join(directory, "manifest.json"), { force: true });
await run("cargo", [
  "build",
  "--locked",
  "--release",
  "--features",
  "allocator",
  "-p",
  "oxc_transform_napi",
]);
const library =
  process.platform === "win32"
    ? "oxc_transform_napi.dll"
    : process.platform === "darwin"
      ? "liboxc_transform_napi.dylib"
      : "liboxc_transform_napi.so";
const helper = join(temporary, "transform.node");
await copyFile(join(root, "target/release", library), helper);
const { transformSync } = createRequire(import.meta.url)(helper) as {
  transformSync: PrepareTransformSync;
};

const oxcRevision = await git(root, ["rev-parse", "HEAD"]);
if (sources?.length) {
  for (const [index, sourceDir] of sources.entries()) {
    const label = basename(sourceDir) || `source-${index}`;
    await prepareLocal(sourceDir, `local/${label}`, `local/${index}-${label}`, oxcRevision);
  }
} else {
  for (const name of ["oxc-ecosystem-ci", "monitor-oxc"]) {
    const checkout = join(temporary, name);
    await clone(`oxc-project/${name}`, checkout);
    await prepare(`oxc-project/${name}`, name, checkout);
  }
  const ecosystem = join(temporary, "oxc-ecosystem-ci");
  const monitor = join(temporary, "monitor-oxc");
  const matrices = (
    await Promise.all(
      ["oxlint", "oxfmt"].map((tool) =>
        json<MatrixEntry[]>(join(ecosystem, `${tool}-matrix.json`)),
      ),
    )
  ).flat();
  const entries = [...new Map(matrices.map((entry) => [entry.path, entry])).values()];
  for (const entry of entries) entry.path = `oxc-ecosystem-ci/repos/${entry.path}`;
  for (const entry of await json<MonitorRepo[]>(join(monitor, "runtime-repos.json"))) {
    const path = `monitor-oxc/repos/${entry.name}`;
    entries.push({ repository: entry.repo, ref: entry.sha, path });
  }
  for (const { repository, path, ref } of entries) {
    const checkout = join(temporary, "checkout");
    await clone(repository, checkout, ref);
    await prepare(repository, path, checkout);
    await rm(checkout, { force: true, recursive: true });
  }
  await prepareLocal(
    join(root, "crates/oxc_react_compiler/fixtures"),
    "oxc-project/oxc",
    "oxc/crates/oxc_react_compiler/fixtures",
    oxcRevision,
  );
}
await writer.closeShard();
await writeFile(
  join(directory, "manifest.json"),
  JSON.stringify(
    {
      version: 2,
      oxcRevision,
      repositories,
      counts: writer.counts,
      extensions,
      preparation: writer.preparation,
      shards: writer.shards,
    },
    null,
    2,
  ) + "\n",
);
const manifest = await verifyCorpus(directory);
console.table(extensions);
console.log(
  `Prepared ${Object.values(manifest.counts).reduce((a, b) => a + b, 0)} inputs in ${manifest.shards.length} shards`,
);
console.log(
  `Dependency installation failures: ${repositories.filter((repo) => repo.installationError).length}`,
);
console.log(`Minifier preparation: ${JSON.stringify(manifest.preparation)}`);
await rm(temporary, { force: true, recursive: true });
