import { transform } from "@astrojs/compiler-rs";

import { mappingsFromSourceMap } from "./from-source-map.mjs";

/** What `@astrojs/ts-content-mapper` could provide next to its output for type checking. */
export function transformRuntime(fileName, content) {
  const { code, map } = transform(content, {
    filename: fileName,
    internalURL: "astro/runtime/server/index.js",
    sourcemap: "external",
    resultScopedSlot: true,
    // Render styles with the component. By default the code imports them from files that only
    // Astro's bundler plugin can load.
    inlineComponentAssets: true,
    resolvePath: (path) => path,
  });
  return {
    text: code,
    extension: ".js",
    mappings: mappingsFromSourceMap(code, content, JSON.parse(map)),
  };
}
