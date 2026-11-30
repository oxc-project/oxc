#!/usr/bin/env node

// oxlint-disable no-console

/**
 * Generate a dynamic matrix for benchmark jobs based on affected components.
 * This script determines which benchmark components need to run based on changed files.
 */

import process from "node:process";
import { getChangedFiles } from "./get-changed-files.mts";
import { getCrateDependencies } from "./utils.mts";

interface MatrixEntry {
  component: string;
  feature: string;
  mode: string;
}

// All available benchmark components
const ALL_COMPONENTS = [
  "lexer",
  "parser",
  "transformer",
  "semantic",
  "minifier",
  "codegen",
  "formatter",
  "pipeline",
  "react_compiler",
  "linter",
];

// Files that when changed affect all benchmarks
const GLOBAL_FILES = [
  "Cargo.lock",
  "rust-toolchain.toml",
  ".github/workflows/benchmark.yml",
  ".github/scripts/generate-benchmark-matrix.mts",
];

/**
 * Check if a changed file can affect benchmarks.
 *
 * Same as `paths` of the `push` trigger in `benchmark.yml`. The `pull_request` trigger has no `paths` filter
 * (see comment there), so PRs check this instead.
 * @param file - Changed file path
 * @returns True if the file can affect benchmarks
 */
function isRelevantFile(file: string): boolean {
  return (
    file === "Cargo.lock"
    || file === "rust-toolchain.toml"
    || file === ".github/workflows/benchmark.yml"
    || (file.endsWith(".rs")
      && (file.startsWith("crates/")
        || file.startsWith("tasks/benchmark/")
        || file.startsWith("tasks/common/")))
  );
}

/**
 * Check if any global files have changed that affect all benchmarks
 * @param changedFiles - Array of changed file paths
 * @returns True if global changes detected
 */
function checkGlobalChanges(changedFiles: string[]): boolean {
  if (!changedFiles || changedFiles.length === 0) {
    return false;
  }

  for (const file of changedFiles) {
    if (GLOBAL_FILES.some((globalFile) => file === globalFile || file.endsWith(`/${globalFile}`))) {
      console.error(`Global file changed: ${file}`);
      return true;
    }
  }

  return false;
}

/**
 * Map component to its feature
 * @param component - Component name
 * @returns Feature name
 */
function getFeatureForComponent(component: string): string {
  if (component === "linter") {
    return "linter";
  }
  if (component === "react_compiler") {
    return "react_compiler";
  }
  return "compiler";
}

/**
 * Build matrix entries for components.
 * `pipeline` additionally runs the memory instrument in the same job.
 * @param components - Component names
 * @returns Matrix entries
 */
function buildMatrixEntries(components: string[]): MatrixEntry[] {
  return components.map((component) => ({
    component,
    feature: getFeatureForComponent(component),
    mode: component === "pipeline" ? "simulation,memory" : "simulation",
  }));
}

/** Cache of cargo tree results keyed by feature */
const depsCache = new Map<string, string[]>();

/**
 * Get dependencies for a specific benchmark component
 * @param component - Component name
 * @returns Array of dependency names
 */
function getComponentDependencies(component: string): string[] {
  const feature = getFeatureForComponent(component);

  const cached = depsCache.get(feature);
  if (cached) {
    return cached;
  }

  const deps = getCrateDependencies("oxc_benchmark", {
    features: feature,
    noDefaultFeatures: true,
  });

  if (deps.length === 0) {
    console.error(`Warning: Could not get dependencies for ${component} (feature: ${feature})`);
  }

  depsCache.set(feature, deps);
  return deps;
}

/**
 * Check if a component is affected by the changed files
 * @param component - Component name
 * @param changedFiles - Array of changed file paths
 * @returns True if component is affected
 */
function isComponentAffected(component: string, changedFiles: string[]): boolean {
  if (!changedFiles || changedFiles.length === 0) {
    return false;
  }

  // Get component dependencies
  const dependencies = getComponentDependencies(component);
  console.error(`Component ${component} dependencies: ${dependencies.join(", ")}`);

  // Check if any dependency files changed
  for (const dep of dependencies) {
    const depPath = `crates/${dep}/`;
    if (changedFiles.some((file) => file.startsWith(depPath))) {
      console.error(`  Component ${component} affected by changes in ${depPath}`);
      return true;
    }
  }

  return false;
}

/**
 * Determine which components are affected by changes
 * @returns Matrix entries for affected components
 */
async function determineAffectedComponents(): Promise<MatrixEntry[]> {
  const changedFiles = await getChangedFiles();

  // Manual trigger - run all benchmarks
  if (changedFiles === null) {
    return buildMatrixEntries(ALL_COMPONENTS);
  }

  // Like the `paths` filter of the `push` trigger, this only decides whether to run at all.
  // Choosing components below uses all changed files.
  if (!changedFiles.some(isRelevantFile)) {
    console.error("No changed files can affect benchmarks - skipping all benchmarks");
    return [];
  }

  // Check for global changes
  if (checkGlobalChanges(changedFiles)) {
    console.error("Global changes detected - will run all benchmarks");
    return buildMatrixEntries(ALL_COMPONENTS);
  }

  // Check benchmark and common task files - affects all components
  if (
    changedFiles.some(
      (file) => file.startsWith("tasks/benchmark/") || file.startsWith("tasks/common/"),
    )
  ) {
    console.error("Benchmark/common task files changed - will run all benchmarks");
    return buildMatrixEntries(ALL_COMPONENTS);
  }

  // If no crate files changed, no benchmarks need to run
  if (!changedFiles.some((file) => file.startsWith("crates/"))) {
    console.error("No crate files changed - skipping cargo tree and all benchmarks");
    return [];
  }

  // Check each component individually
  const affectedComponents: string[] = [];

  for (const component of ALL_COMPONENTS) {
    console.error(`\nChecking component: ${component}`);
    if (isComponentAffected(component, changedFiles)) {
      affectedComponents.push(component);
    }
  }

  if (affectedComponents.length === 0) {
    console.error("\nNo components were affected by the changes");
  } else {
    console.error(`\nAffected components: ${affectedComponents.join(", ")}`);
  }

  return buildMatrixEntries(affectedComponents);
}

/**
 * Main entry point
 */
async function main(): Promise<void> {
  try {
    const affectedComponents = await determineAffectedComponents();

    // Output the matrix as JSON array
    // This will be captured by GitHub Actions
    console.log(JSON.stringify(affectedComponents));

    // Set GitHub Actions notice
    if (affectedComponents.length === 0) {
      console.error(
        "::notice title=No benchmarks to run::No components were affected by the changes",
      );
    } else {
      const componentNames = affectedComponents.map((obj) => obj.component).join(", ");
      console.error(`::notice title=Running benchmarks::Affected components: ${componentNames}`);
    }

    process.exit(0);
  } catch (error) {
    console.error("Error generating benchmark matrix:", error);
    // On error, run all benchmarks as a fallback
    const fallbackMatrix = buildMatrixEntries(ALL_COMPONENTS);
    console.log(JSON.stringify(fallbackMatrix));
    process.exit(0);
  }
}

// Run the script
void main();
