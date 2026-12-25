use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Configure Vitest plugin rules.
///
/// See [eslint-plugin-vitest](https://github.com/vitest-dev/eslint-plugin-vitest)'s
/// configuration for a full reference.
#[derive(Debug, Clone, Deserialize, Serialize, Default, JsonSchema, PartialEq, Eq)]
pub struct VitestPluginSettings {
    /// Whether to enable typecheck mode for Vitest rules.
    ///
    /// In the upstream plugin this makes rules consult TypeScript type
    /// information. Oxlint does not run a type checker, so the rules
    /// approximate the setting:
    ///
    /// - `valid-title` still reports `it`/`test` titles that are not string
    ///   literals, but it cannot accept function-, class- or string-typed
    ///   titles. For `describe` blocks it skips the must-be-a-string check,
    ///   while the other title checks (empty title, leading or trailing
    ///   spaces, duplicate prefix, `disallowedWords`, `mustMatch` and
    ///   `mustNotMatch`) still run.
    /// - `prefer-describe-function-title` skips its check for string titles
    ///   entirely, because it cannot tell whether an imported name refers to
    ///   a function or class.
    #[serde(default)]
    pub typecheck: bool,
}
