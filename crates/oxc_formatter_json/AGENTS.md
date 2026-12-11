# Coding agent guides for `crates/oxc_formatter_json`

Follow @../oxc_formatter_core/FORMATTER_POLICY.md , this file holds only the JSON-specific rules and translations.
Known divergences live in DIVERGENCES.md.

## Overview

Prettier compatible JSON/JSONC/JSON5/JSON.stringify formatter (`oxfmt`'s Tier 1 backend), using the `oxc_formatter_core` APIs.

- Parses with `oxc_parser`, not `serde_json`
  - For Prettier, JSON is not spec compliant JSON
  - They are subsets of JS expression syntax, so the comments, unquoted key, etc... are allowed as input
  - Per-variant rules: the doc comments on `JsonVariant` (`src/options.rs`)
- A simplified, independent reimplementation that does not share `oxc_formatter`'s code
  - As a result, although Prettier's JSON (especially JSON5) behaves like JS, as a formatter implementation, they should be distinguished and kept from interfering with each other
  - So, just use `oxc_formatter` (`crates/oxc_formatter/`) as the canonical reference
    - For layout / comment / blank-line decisions when the simplified version is unclear or diverges from Prettier
  - The narrow JSON grammar pays off in speed as well, free of the JS path's expression-kind dispatch, parens, and trivia overhead
