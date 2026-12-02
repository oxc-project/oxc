#!/usr/bin/env node

// oxlint-disable no-console

/**
 * Get changed files from GitHub events (pull request or push).
 * This module provides a reusable function for detecting changed files.
 */

import fs from "node:fs";
import https from "node:https";
import process from "node:process";
import { getErrorMessage } from "./utils.mts";

interface GitHubFile {
  filename: string;
}

interface GitHubFilesResponse {
  files?: GitHubFile[];
}

interface PullRequestEvent {
  pull_request?: {
    base: { ref: string };
    head: { sha: string };
    stack?: { base: { ref: string; sha?: string } } | null;
  };
}

interface StackComparison {
  base: string;
  head: string;
}

/**
 * Make a GitHub API request
 * @param path - API path
 * @returns API response
 */
function githubApi<T>(path: string): Promise<T> {
  return new Promise((resolve, reject) => {
    const headers: Record<string, string> = {
      "User-Agent": "oxc-changed-files",
      Accept: "application/vnd.github.v3+json",
    };

    // Add authorization if token is available
    const token = process.env.GITHUB_TOKEN;
    if (token) {
      headers["Authorization"] = `token ${token}`;
    }

    const options: https.RequestOptions = {
      hostname: "api.github.com",
      path,
      headers,
    };

    https
      .get(options, (res) => {
        let data = "";
        res.on("data", (chunk: Buffer) => (data += chunk));
        res.on("end", () => {
          if (res.statusCode === 200) {
            resolve(JSON.parse(data) as T);
          } else {
            reject(new Error(`GitHub API error: ${res.statusCode} ${data}`));
          }
        });
      })
      .on("error", reject);
  });
}

/**
 * Get all changed files for a PR, paginating through all pages
 * @param repository - Repository name (owner/repo)
 * @param prNumber - Pull request number
 * @returns Array of changed file paths
 */
async function getPrChangedFiles(repository: string, prNumber: string): Promise<string[]> {
  const perPage = 100;
  const files: string[] = [];
  let page = 1;
  let prFiles: GitHubFile[];
  do {
    // oxlint-disable-next-line no-await-in-loop -- sequential pagination requires await in loop
    prFiles = await githubApi<GitHubFile[]>(
      `/repos/${repository}/pulls/${prNumber}/files?per_page=${perPage}&page=${page}`,
    );
    for (const f of prFiles) {
      files.push(f.filename);
    }
    page++;
  } while (prFiles.length >= perPage);
  return files;
}

/**
 * If this PR is in a native GitHub stack, above its lowest unmerged PR, get the commits to compare
 * to find all the stack's changes up to this PR.
 *
 * CI skips most jobs on PRs in the middle of a stack, and relies on the top PR's run to cover their changes
 * (see comment above `jobs` in `.github/workflows/ci.yml`). But a stacked PR's own diff is only against
 * the PR below it, so it'd miss changes made in the PRs below.
 *
 * @returns Commits to compare, or `null` if PR's own diff is sufficient
 */
function getStackComparison(): StackComparison | null {
  const eventPath = process.env.GITHUB_EVENT_PATH;
  if (!eventPath) return null;
  const pr = (JSON.parse(fs.readFileSync(eventPath, "utf8")) as PullRequestEvent).pull_request;
  const stack = pr?.stack;
  if (!pr || !stack || pr.base.ref === stack.base.ref) return null;
  return { base: stack.base.sha || stack.base.ref, head: pr.head.sha };
}

/**
 * For a push, get the commit the branch pointed to before the push.
 *
 * A push can add several commits, e.g. when the merge queue merges a group of PRs, or a whole stack, in one go.
 * Comparing with this commit finds the changes in all of them, not just the last one.
 *
 * @returns Commit SHA, or `null` if not available
 */
function getPushBefore(): string | null {
  const eventPath = process.env.GITHUB_EVENT_PATH;
  if (!eventPath) return null;
  const { before } = JSON.parse(fs.readFileSync(eventPath, "utf8")) as { before?: unknown };
  // `before` is all zeros if the push created the branch
  if (typeof before !== "string" || /^0+$/.test(before)) return null;
  return before;
}

/**
 * Get all files changed between 2 commits (3-dot diff, like a PR's diff)
 * @param repository - Repository name (owner/repo)
 * @param base - Base commit SHA or ref
 * @param head - Head commit SHA
 * @returns Array of changed file paths
 */
async function getComparisonChangedFiles(
  repository: string,
  base: string,
  head: string,
): Promise<string[]> {
  // `compare` API lists at most 300 files. If it hits that limit, the list may be incomplete.
  const MAX_FILES = 300;
  const comparison = await githubApi<GitHubFilesResponse>(
    `/repos/${repository}/compare/${base}...${head}`,
  );
  if (!Array.isArray(comparison.files) || comparison.files.length >= MAX_FILES) {
    throw new Error(`Comparison of ${base}...${head} may not list all changed files`);
  }
  return comparison.files.map((f) => f.filename);
}

/**
 * Get changed files based on the GitHub event type
 * @returns Array of changed file paths, or null to signal "run all"
 */
export async function getChangedFiles(): Promise<string[] | null> {
  const eventName = process.env.GITHUB_EVENT_NAME;
  const repository = process.env.GITHUB_REPOSITORY;
  const sha = process.env.GITHUB_SHA;
  const prNumber = process.env.GITHUB_PR_NUMBER;
  const ref = process.env.GITHUB_REF;

  console.error(`Event: ${eventName}`);
  console.error(`Repository: ${repository}`);
  console.error(`SHA: ${sha}`);
  console.error(`Ref: ${ref}`);

  if (eventName === "workflow_dispatch") {
    console.error("Manual trigger - returning null (run all)");
    return null; // Signal to run all
  }

  let files: string[] = [];

  try {
    if (eventName === "pull_request" && repository && prNumber) {
      const stack = getStackComparison();
      if (stack) {
        console.error(
          `PR #${prNumber} is above the bottom of a stack. Getting changed files since stack base ${stack.base}`,
        );
        files = await getComparisonChangedFiles(repository, stack.base, stack.head);
      } else {
        // For PR, use GitHub API to get changed files (paginated)
        console.error(`Getting changed files for PR #${prNumber}`);
        files = await getPrChangedFiles(repository, prNumber);
      }
    } else if (eventName === "push" && sha && repository) {
      // A push can add several commits, so compare with where the branch was before the push,
      // not just the last commit with its parent
      const before = getPushBefore();
      if (before === null) {
        console.error("Push has no previous commit - returning null (run all)");
        return null; // Signal to run all
      }
      console.error(`Getting changed files for push ${before}...${sha}`);
      files = await getComparisonChangedFiles(repository, before, sha);
    } else if (sha && repository) {
      // Merge queue: compare this entry's commit with its parent. That's only this PR's changes,
      // but each PR ahead of it in the queue gets its own run, which covers that PR's changes.
      console.error(`Getting changed files for commit ${sha}`);
      const commit = await githubApi<GitHubFilesResponse>(`/repos/${repository}/commits/${sha}`);
      files = commit.files ? commit.files.map((f) => f.filename) : [];
    } else {
      // No valid parameters for API calls
      console.error("Error: Missing required environment variables for GitHub API");
      console.error("Returning null (run all) as fallback");
      return null; // Signal to run all
    }
  } catch (error) {
    console.error(`Error getting changed files via API: ${getErrorMessage(error)}`);
    console.error("Returning null (run all) as fallback");
    return null; // Signal to run all
  }

  console.error(`Changed files (${files.length}):`);
  files.forEach((f) => console.error(`  - ${f}`));

  return files;
}

// If run directly as a script, output changed files as JSON
if (import.meta.main) {
  getChangedFiles()
    .then((files) => {
      console.log(JSON.stringify(files));
      process.exit(0);
    })
    .catch((error: unknown) => {
      console.error("Error:", error);
      console.log(JSON.stringify(null));
      process.exit(1);
    });
}
