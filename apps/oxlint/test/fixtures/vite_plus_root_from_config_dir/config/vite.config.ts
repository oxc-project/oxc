import { defineConfig } from "vite-plus";

// The CLI runs in the parent directory. Reading tool settings must not resolve the Vite project.
export default defineConfig({
  plugins: [
    {
      name: "assert-no-resolution",
      configResolved() {
        throw new Error("Unexpected Vite config resolution");
      },
    },
  ],
  lint: {
    rules: {
      "no-debugger": "error",
    },
  },
});
