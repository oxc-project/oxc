// oxlint-disable no-console

import { execSync } from "node:child_process";
import { copyFileSync, mkdirSync, readdirSync } from "node:fs";
import { join } from "node:path";

const oxfmtDirPath = join(import.meta.dirname, ".."),
  distDirPath = join(oxfmtDirPath, "dist");

console.log("Building with vp pack...");
execSync("pnpm vp pack", { stdio: "inherit", cwd: oxfmtDirPath });

console.log("Copying `.node` files...");

for (const filename of readdirSync(join(oxfmtDirPath, "src-js"))) {
  if (!filename.endsWith(".node")) continue;
  copyFile(join(oxfmtDirPath, "src-js", filename), join(distDirPath, filename));
}

console.log("Build complete!");

function copyFile(srcPath: string, destPath: string): void {
  mkdirSync(join(destPath, ".."), { recursive: true });
  copyFileSync(srcPath, destPath);
  console.log(`- Copied ${srcPath.split("/").pop()}`);
}
