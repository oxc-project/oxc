import { playwright } from "vite-plus/test/browser-playwright";
import path from "node:path";
import { defineConfig } from "vite-plus";

export default defineConfig({
  define: {
    "process.env.NODE_DEBUG_NATIVE": '"wasi"',
  },
  test: {
    dir: "test-browser",
    browser: {
      enabled: true,
      provider: playwright(),
      instances: [
        {
          browser: "chromium",
        },
      ],
    },
  },
  resolve: {
    alias: {
      "@oxc-parser/binding-wasm32-wasip1": path.resolve("npm-dir/wasm32-wasip1"),
    },
  },
  server: {
    headers: {
      "Cross-Origin-Embedder-Policy": "require-corp",
      "Cross-Origin-Opener-Policy": "same-origin",
    },
  },
});
