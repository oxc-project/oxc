import { createHash } from "node:crypto";

import { compileScript, compileStyle, parse } from "vue/compiler-sfc";

import { mappingsFromSourceMap } from "./from-source-map.mjs";

/** What `@vue/content-mapper` could provide next to its output for type checking. */
export function transformRuntime(fileName, content) {
  const { descriptor, errors } = parse(content, { filename: fileName });
  if (errors.length > 0) throw errors[0];

  const id = `data-v-${createHash("sha256").update(content).digest("hex").slice(0, 8)}`;
  const script = compileScript(descriptor, {
    id,
    inlineTemplate: true,
    genDefaultAs: "component",
    templateOptions: { scoped: descriptor.styles.some((style) => style.scoped) },
  });
  const text = `${script.content}\ncomponent.__scopeId = "${id}";\nexport default component;\n`;

  return {
    text,
    extension: script.lang === "ts" ? ".ts" : ".js",
    mappings: mappingsFromSourceMap(text, content, script.map),
    supplemental: descriptor.styles.map((style) => ({
      text: compileStyle({ id, filename: fileName, source: style.content, scoped: style.scoped })
        .code,
      extension: ".css",
    })),
  };
}
