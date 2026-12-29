// Compile components to JavaScript, then run them and click their button.
/* oxlint-disable no-console */

import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { SourceMap } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

import { Window } from "happy-dom";

import { mappedTransformSync } from "../../index.js";

const window = new Window();
for (const name of Object.getOwnPropertyNames(window)) {
  if (!(name in globalThis)) globalThis[name] = window[name];
}
Object.assign(globalThis, { window, document: window.document, Event: window.Event });

const examples = [
  {
    file: "Clicker.vue",
    mapper: "./runtime/vue.mjs",
    async mount(component, target, props) {
      const { createApp, nextTick } = await import("vue");
      createApp(component, props).mount(target);
      return nextTick;
    },
  },
  {
    file: "Clicker.svelte",
    mapper: "./runtime/svelte.mjs",
    async mount(component, target, props) {
      const { mount, tick } = await import("svelte");
      mount(component, { target, props });
      return tick;
    },
  },
];

const root = import.meta.dirname;
const outDirectory = join(root, "dist");
mkdirSync(outDirectory, { recursive: true });

async function run({ file, mapper, mount }) {
  const source = readFileSync(join(root, "src", file), "utf8");
  const { transformRuntime } = await import(mapper);
  const mapped = transformRuntime(file, source);
  const { code, map, errors } = mappedTransformSync(file, source, mapped, {
    sourcemap: true,
    typescript: { onlyRemoveTypeImports: true },
  });
  assert.deepEqual(errors, []);

  // `count` in `increment` must map to the line and column it has in the original file.
  const statement = /count\b.*step/;
  const position = (text) => {
    const line = text.split("\n").findIndex((content) => statement.test(content));
    return [line, text.split("\n")[line].search(statement)];
  };
  const entry = new SourceMap(map).findEntry(...position(code));
  assert.deepEqual([entry.originalLine, entry.originalColumn], position(source));

  const outFile = join(outDirectory, `${file}.js`);
  writeFileSync(outFile, code);
  const component = (await import(pathToFileURL(outFile))).default;
  const target = document.createElement("div");
  document.body.append(target);
  const update = await mount(component, target, { step: 3 });
  const button = target.querySelector("button");
  assert.equal(button.textContent, "😀 0");
  button.dispatchEvent(new Event("click", { bubbles: true }));
  await update();
  assert.equal(button.textContent, "😀 6");

  // The style must select the rendered button.
  const [style] = mapped.supplemental;
  assert.ok(button.matches(style.text.slice(0, style.text.indexOf("{")).trim()));

  console.log(`\n===== ${file} =====\n\n${code}\n${style.text.trim()}\n\n${target.innerHTML}`);
}

for (const example of examples) {
  // oxlint-disable-next-line no-await-in-loop
  await run(example);
}
await window.happyDOM.close();
