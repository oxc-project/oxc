// oxlint-disable no-console

import { join as pathJoin } from "path";
import type { Reporter, SerializedError, TestModule, TestRunEndReason } from "vitest/node";

const currentDir = pathJoin(import.meta.dirname, "./"),
  rootDir = pathJoin(currentDir, "../../");

export default class CustomReporter implements Reporter {
  onTestRunEnd(
    testModules: ReadonlyArray<TestModule>,
    unhandledErrors: readonly SerializedError[],
    reason: TestRunEndReason,
  ): void {
    if (reason === "interrupted") throw new Error("Vitest was interrupted");
    for (const error of unhandledErrors) {
      // A synchronous assertion may fail before the fixture awaits a rejected promise.
      const owner = testModules.find((module) => module.moduleId === error.VITEST_TEST_PATH);
      if (owner?.state() !== "failed") {
        throw new Error("Unhandled error outside a failed fixture", { cause: error });
      }
      console.error(formatMessage(error.stack ?? error.message));
    }
    console.log(`node: ${process.version}`);
    const numTotalTestSuites = testModules.length;
    const numPassedTestSuites = testModules.filter(
      (testModule) => testModule.state() === "passed",
    ).length;

    const percentPassed = ((numPassedTestSuites * 100) / numTotalTestSuites).toFixed(2);
    console.log(`\nPassed: ${numPassedTestSuites} of ${numTotalTestSuites} (${percentPassed}%)`);

    const failed = testModules.filter((module) => module.state() === "failed");
    if (numPassedTestSuites + failed.length !== numTotalTestSuites) {
      throw new Error("Vitest skipped execution fixtures");
    }
    if (failed.length) console.log("\nFailures:");

    for (const testModule of failed) {
      const name = testModule.moduleId.replace(currentDir, "./");
      const moduleErrors = testModule.errors();
      const message =
        moduleErrors.length > 0
          ? moduleErrors.map((error) => formatMessage(error.stack ?? error.message)).join("\n")
          : [...testModule.children.allTests("failed")]
              .flatMap((test) => test.result().errors ?? [])
              .map((error) => formatMessage(error.stack ?? error.message))
              .join("\n");
      console.log();
      console.log(name);
      console.log(message);
    }
    console.log(`OXC_EXEC_END ${numTotalTestSuites} ${failed.length ? 1 : 0}`);
  }
}

function formatMessage(message: string): string {
  return message
    .split("\n")
    .filter(
      (line) =>
        !/[\\/]node_modules[\\/]vitest[\\/]/.test(line)
        && line.trim() !== "at new Promise (<anonymous>)",
    )
    .map((line) =>
      line
        .replace("file://", "")
        .replace(rootDir, "./")
        .replace(
          /(?:[A-Za-z]:)?\.?[\\/](?:[^\s()"'`]*[\\/])?node_modules[\\/]([^\s()"'`]*)/g,
          (_, path: string) => `./node_modules/${path.replaceAll("\\", "/")}`,
        ),
    )
    .join("\n");
}
