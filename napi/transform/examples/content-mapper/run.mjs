/* oxlint-disable no-console */
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { mappedIsolatedDeclarationSync } from "../../index.js";
import { startMapper } from "./mapper.mjs";

const examples = [
  { file: "Counter.svelte", mapper: "@sveltejs/ts-content-mapper" },
  { file: "Card.astro", mapper: "@astrojs/ts-content-mapper" },
  { file: "button.module.css", mapper: "@css-modules-kit/content-mapper" },
  // Its mapper does not write an explicit type for the component.
  { file: "Counter.vue", mapper: "@vue/content-mapper", expectedError: "TS9037" },
];

const root = import.meta.dirname;
const configFileName = join(root, "tsconfig.json");
const { compilerOptions } = JSON.parse(readFileSync(configFileName, "utf8"));

async function generate(file, name) {
  const fileName = join(root, "src", file);
  const source = readFileSync(fileName, "utf8");
  const packageDirectory = join(root, "node_modules", name);
  const mapper = await startMapper(packageDirectory, configFileName, compilerOptions);
  const mapped = await mapper.transform(fileName, source);
  mapper.stop();
  return mappedIsolatedDeclarationSync(file, source, mapped);
}

const results = await Promise.all(examples.map(({ file, mapper }) => generate(file, mapper)));

for (const [index, { code, errors }] of results.entries()) {
  const { file, expectedError } = examples[index];
  console.log(`\n===== ${file} =====\n`);
  for (const error of errors) console.log(error.codeframe);
  if (errors.length === 0) console.log(code);

  const asExpected = expectedError
    ? errors.length === 1 && errors[0].message.includes(expectedError)
    : errors.length === 0;
  if (!asExpected) {
    console.log(`Unexpected result for ${file}`);
    process.exitCode = 1;
  }
}
