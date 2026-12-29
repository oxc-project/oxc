import { compile } from "svelte/compiler";

import { mappingsFromSourceMap } from "./from-source-map.mjs";

/** What `@sveltejs/ts-content-mapper` could provide next to its output for type checking. */
export function transformRuntime(fileName, content) {
  const { js, css } = compile(content, { filename: fileName, css: "external" });
  return {
    text: js.code,
    extension: ".js",
    mappings: mappingsFromSourceMap(js.code, content, js.map),
    supplemental: css ? [{ text: css.code, extension: ".css" }] : [],
  };
}
