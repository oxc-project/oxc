// oxlint-disable no-console, no-await-in-loop

import { exec, spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { promisify } from "node:util";
import pkg from "../package.json" with { type: "json" };
import { EXTERNALS_DIR } from "./shared.ts";

const execAsync = promisify(exec);

// `repo` is `<owner>/<name>` plus the directory to take, `version` is any ref (a tag or a commit)
export const sources = [
  // Prettier's own suite (`run_prettier.ts`)
  {
    name: "prettier",
    repo: "prettier/prettier/tests/format",
    version: pkg.dependencies.prettier,
  },
  // js-in-vue
  {
    name: "vue-vben-admin",
    repo: "vbenjs/vue-vben-admin/packages",
    version: "v5.6.0",
  },
  // html-in-js
  {
    name: "webawesome",
    repo: "shoelace-style/webawesome/packages/webawesome/src/components",
    version: "v3.6.0",
  },
  // svelte
  {
    name: "plugin-svelte",
    repo: "sveltejs/prettier-plugin-svelte/test/formatting/samples",
    version: `prettier-plugin-svelte@${pkg.dependencies["prettier-plugin-svelte"]}`,
  },
  {
    name: "plugin-svelte-printer",
    repo: "sveltejs/prettier-plugin-svelte/test/printer/samples",
    version: `prettier-plugin-svelte@${pkg.dependencies["prettier-plugin-svelte"]}`,
  },
  // At rsvelte's corpus commits (baseballyama/rsvelte `corpus/_registry/sources.json`), whose formatter matches the plugin on them:
  // a Svelte 5 component library (snippets, `bind:`, spreads, Tailwind), an app's components (`on:`, `style:`, `<style>`, `{#await}`, `<svelte:*>`),
  // and a headless one (`{@render}`, spreads of machine props, `<svelte:element>`)
  {
    name: "shadcn-svelte",
    repo: "huntabyte/shadcn-svelte/docs/src/lib/registry/ui",
    version: "dabbd4c00fbca1feef29a2a155b2eecf6bb4ea7a",
  },
  {
    name: "appwrite-console",
    repo: "appwrite/console/src/lib/components",
    version: "95d2265c7802723a4908e004a1e4d209c163d7b6",
  },
  {
    name: "skeleton-svelte",
    repo: "skeletonlabs/skeleton/packages/skeleton-svelte/src/components",
    version: "d910f5096c4e96b5901eda84d5a5b46e582806f1",
  },
  // astro
  {
    name: "plugin-astro",
    repo: "withastro/prettier-plugin-astro/test/fixtures",
    version: `v${pkg.dependencies["prettier-plugin-astro"]}`,
  },
  {
    name: "astro-starlight",
    repo: "withastro/starlight/packages/starlight",
    version: "@astrojs/starlight@0.43.2",
  },
  {
    name: "astro-examples",
    repo: "withastro/astro/examples",
    version: "astro@7.4.9",
  },
  {
    name: "astrowind",
    repo: "arthelokyo/astrowind/src",
    version: "v1.0.0-beta.65",
  },
  {
    name: "fulldev-ui",
    repo: "fulldotdev/ui/src",
    version: "v0.20.0",
  },
  // graphql
  {
    name: "gitlab",
    repo: "gitlabhq/gitlabhq/app/assets",
    version: "v16.9.0",
  },
  // angular
  {
    name: "angular-adev",
    repo: "angular/angular/adev/src",
    // Pin to a commit (2026-11 main), whose templates use the syntax of the next release
    version: "ca92b968b8ec43ec2037302ac5e1104948aea924",
  },
  {
    name: "angular-devtools",
    repo: "angular/angular/devtools",
    version: "ca92b968b8ec43ec2037302ac5e1104948aea924",
  },
  {
    name: "angular-components",
    repo: "angular/components/src",
    // Pin to a commit (2026-11 main), as angular/angular
    version: "5eb7a34a082e5f9736711938972cc2984265f5a9",
  },
  {
    name: "bitwarden-components",
    repo: "bitwarden/clients/libs/components",
    version: "web-v2026.11.0",
  },
  {
    name: "bitwarden-angular",
    repo: "bitwarden/clients/libs/angular",
    version: "web-v2026.11.0",
  },
  {
    name: "bitwarden-web",
    repo: "bitwarden/clients/apps/web/src/app",
    version: "web-v2026.11.0",
  },
  {
    name: "bitwarden-license-web",
    repo: "bitwarden/clients/bitwarden_license/bit-web/src/app",
    version: "web-v2026.11.0",
  },
  // less
  {
    name: "ng-zorro-antd",
    repo: "NG-ZORRO/ng-zorro-antd",
    version: "21.3.1",
  },
  // yaml
  {
    name: "aws-cloudformation-templates",
    repo: "aws-cloudformation/aws-cloudformation-templates",
    // No maintained tags; pin to a commit (2026-07 main)
    version: "a0f43bc6d20813052892546f445037cf84c75b54",
  },
  {
    name: "gitlab-ci-templates",
    repo: "gitlabhq/gitlabhq/lib/gitlab/ci/templates",
    version: "v16.9.0",
  },
  // css (css modules)
  {
    name: "mantine",
    repo: "mantinedev/mantine/packages/@mantine",
    version: "9.3.2",
  },
  {
    name: "docusaurus",
    repo: "facebook/docusaurus/packages/docusaurus-theme-classic/src",
    version: "v3.9.2",
  },
  // markdown
  {
    name: "mdn-learn",
    repo: "mdn/content/files/en-us/learn_web_development/core",
    // No tags; pin to a commit (2026-10 main)
    version: "5137b45128dcf07ac636da68184f00aab30ec1cc",
  },
  {
    name: "mdn-css-guides",
    repo: "mdn/content/files/en-us/web/css/guides",
    version: "5137b45128dcf07ac636da68184f00aab30ec1cc",
  },
  // html
  {
    name: "vite",
    repo: "vitejs/vite/playground",
    version: "v8.3.5",
  },
  {
    name: "mdn-learning-area",
    repo: "mdn/learning-area",
    // No tags; pin to a commit (2026-10 main)
    version: "21973263ba859ff3477919087b488157f9d618a6",
  },
  {
    name: "mdn-dom-examples",
    repo: "mdn/dom-examples",
    // No tags; pin to a commit (2026-10 main)
    version: "03ae1ffb325a9202d3a64f26ab5b8361392a5368",
  },
  // jsdoc
  {
    name: "svelte",
    repo: "sveltejs/svelte/packages/svelte/src",
    version: "svelte@5.57.0",
  },
];

type Source = (typeof sources)[number];

/** By its stamp, written last, so a half-downloaded tree never counts. */
const isDownloaded = ({ name, repo, version }: Source) => {
  const stamp = join(EXTERNALS_DIR, name, ".version");
  return existsSync(stamp) && readFileSync(stamp, "utf8").trim() === `${repo}#${version}`;
};

/** Throws unless every source in `names` is downloaded at its pinned version, a runner reading an older one reports wrong. */
export function assertDownloaded(names: string[]) {
  const stale = sources.filter((source) => names.includes(source.name) && !isDownloaded(source));
  if (stale.length > 0) {
    const list = stale.map(({ name, version }) => `${name}@${version}`).join(", ");
    throw new Error(`Not downloaded: ${list}, run \`download-externals\``);
  }
}

if (import.meta.main) {
  // Names given as arguments (e.g. `prettier`) narrow the download, none means every source
  const names = process.argv.slice(2);

  // Group sources by archive, so an archive shared by several sources downloads once.
  const sourcesByArchive = Map.groupBy(
    names.length === 0 ? sources : sources.filter(({ name }) => names.includes(name)),
    ({ repo, version }) => `${repo.split("/").slice(0, 2).join("/")}#${version}`,
  );

  await Promise.all(
    [...sourcesByArchive.values()].map(async (group) => {
      const stale = group.filter((source) => {
        const upToDate = isDownloaded(source);
        if (upToDate) console.log(`Up-to-date: ${source.name}@${source.version}`);
        return !upToDate;
      });
      if (stale.length === 0) return;

      const [owner, repoName] = group[0].repo.split("/");
      const { version } = group[0];
      console.log(`Downloading ${owner}/${repoName}@${version}...`);
      const tmp = mkdtempSync(join(tmpdir(), "oxfmt-externals-"));
      const tarball = join(tmp, "archive.tar.gz");
      await execAsync(
        `curl -fsSL -o "${tarball}" https://codeload.github.com/${owner}/${repoName}/tar.gz/${version}`,
      );
      const top = await topDirectory(tarball);

      for (const { name, repo } of stale) {
        const dest = join(EXTERNALS_DIR, name);
        rmSync(dest, { recursive: true, force: true });
        mkdirSync(dest, { recursive: true });
        const subdir = repo.split("/").slice(2);
        await execAsync(
          `tar -xzf "${tarball}" -C "${dest}" --strip-components=${subdir.length + 1} "${[top, ...subdir].join("/")}"`,
        );
        writeFileSync(join(dest, ".version"), `${repo}#${version}`);
        console.log(`Done: ${name}@${version}`);
      }
      rmSync(tmp, { recursive: true });
    }),
  );
}

/** The archive's top directory, GitHub's `<name>-<ref>` with the ref normalized (e.g. no leading `v`). */
async function topDirectory(tarball: string) {
  const tar = spawn("tar", ["-tzf", tarball]);
  const [line] = await once(createInterface({ input: tar.stdout }), "line");
  tar.kill();
  return line.split("/")[0];
}
