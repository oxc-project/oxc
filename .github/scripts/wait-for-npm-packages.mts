#!/usr/bin/env node
/* eslint-disable no-await-in-loop, no-console */

import fs from "node:fs";
import path from "node:path";
import process from "node:process";
import { getErrorMessage } from "./utils.mts";

interface PackageJson {
  name: string;
  version: string;
}

interface PackageMetadata {
  dist: { tarball: string };
}

const sleep = (milliseconds: number): Promise<void> =>
  new Promise((resolve) => setTimeout(resolve, milliseconds));

async function waitForPackage(packageDir: string): Promise<void> {
  const { name, version } = JSON.parse(
    fs.readFileSync(path.join(packageDir, "package.json"), "utf8"),
  ) as PackageJson;
  const spec = `${name}@${version}`;
  const metadataUrl = `https://registry.npmjs.org/${encodeURIComponent(name)}/${encodeURIComponent(version)}`;
  const deadline = Date.now() + 24 * 60 * 60 * 1000;

  while (Date.now() < deadline) {
    try {
      const metadata = await fetch(metadataUrl, {
        headers: { "cache-control": "no-cache" },
        signal: AbortSignal.timeout(30_000),
      });
      if (!metadata.ok) throw new Error();

      const { dist } = (await metadata.json()) as PackageMetadata;
      const tarball = await fetch(dist.tarball, {
        headers: { "cache-control": "no-cache", range: "bytes=0-0" },
        signal: AbortSignal.timeout(30_000),
      });
      await tarball.body?.cancel();
      if (!tarball.ok) throw new Error();

      console.log(`✓ ${spec} is available.`);
      return;
    } catch {
      await sleep(10_000);
    }
  }

  throw new Error(`Timed out waiting for ${spec}.`);
}

Promise.all(process.argv.slice(2).map(waitForPackage)).catch((error: unknown) => {
  console.error(`::error::${getErrorMessage(error)}`);
  process.exit(1);
});
