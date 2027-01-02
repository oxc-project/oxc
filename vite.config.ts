import { defineConfig } from "vite-plus";

// Lint and format configs live in `oxlintrc.json` and `oxfmtrc.jsonc` (passed with `-c`),
// not in `lint` / `fmt` fields here. In Vite+ mode, oxlint and oxfmt discover `vite.config.ts`
// in ancestor directories, so the repo's config would leak into their Vite+ test fixtures.
export default defineConfig({
  staged: {
    "*": "vp fmt -c oxfmtrc.jsonc --no-error-on-unmatched-pattern",
    // `rustfmt` does not read the edition from `Cargo.toml`
    "*.rs": "rustfmt --edition 2024",
  },
});
