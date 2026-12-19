/**
 * Common utilities for GitHub Actions scripts
 */

// oxlint-disable no-console

import { execSync } from "node:child_process";

interface CrateDependencyOptions {
  /** Features to enable */
  features?: string;
  /** Disable default features */
  noDefaultFeatures?: boolean;
}

/**
 * Get the message of a thrown value
 * @param error - Thrown value
 * @returns Error message
 */
export function getErrorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/**
 * Execute a shell command and return the output
 * @param command - Command to execute
 * @returns Command output
 */
export function exec(command: string): string {
  try {
    return execSync(command, {
      encoding: "utf-8",
      stdio: ["ignore", "pipe", "ignore"],
      maxBuffer: 16 * 1024 * 1024,
    }).trim();
  } catch (error) {
    console.error(`Error executing command: ${command}`);
    console.error(getErrorMessage(error));
    throw error;
  }
}

/**
 * Get dependencies for one or more crates using cargo tree
 * @param packages - Package name(s) to query
 * @param options - Additional options
 * @returns Array of dependency crate names (excluding the queried package(s))
 */
export function getCrateDependencies(
  packages: string | string[],
  options: CrateDependencyOptions = {},
): string[] {
  const pkgs = Array.isArray(packages) ? packages : [packages];
  const packageArgs = pkgs.map((pkg) => `-p ${pkg}`).join(" ");

  let command = `cargo tree ${packageArgs} -f '{lib}' -e normal --prefix none`;

  if (options.features) {
    command += ` --features ${options.features}`;
  }

  if (options.noDefaultFeatures) {
    command += " --no-default-features";
  }

  const output = exec(command);

  const deps = output
    .split("\n")
    .map((dep) => dep.replace(/\s+\(\*\)$/u, ""))
    .filter((dep) => dep && dep.includes("oxc") && !pkgs.includes(dep));

  if (deps.length === 0) {
    console.error(`Warning: Could not get dependencies for ${pkgs.join(", ")}`);
    return [];
  }

  return Array.from(new Set(deps)).sort();
}

/**
 * Check if any changed files affect specified crates or paths
 * @param changedFiles - Array of changed file paths, or null
 * @param crates - Array of crate names to check
 * @param additionalPaths - Additional paths to check (e.g., 'tasks/benchmark/')
 * @returns True if any file affects the specified crates or paths
 */
export function checkFilesAffectCrates(
  changedFiles: string[] | null,
  crates: string[],
  additionalPaths: string[] = [],
): boolean {
  if (!changedFiles || changedFiles.length === 0) {
    return false;
  }

  // Check if any changed file affects a crate
  for (const crate of crates) {
    const cratePath = `crates/${crate}/`;
    if (changedFiles.some((file) => file.startsWith(cratePath))) {
      console.error(`File affects crate ${crate}`);
      return true;
    }
  }

  // Check additional paths
  for (const path of additionalPaths) {
    if (changedFiles.some((file) => file.startsWith(path))) {
      console.error(`File affects path ${path}`);
      return true;
    }
  }

  return false;
}
