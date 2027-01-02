#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
use std::sync::{
    OnceLock,
    atomic::{AtomicU32, Ordering},
};
use std::{path::PathBuf, sync::Arc};

use rustc_hash::FxHashSet;

mod categories;
mod config_builder;
mod config_store;
mod env;
mod external_plugins;
mod globals;
mod ignore_matcher;
mod overrides;
mod oxlintrc;
pub mod plugins;
mod rules;
mod settings;
pub use config_builder::{ConfigBuilderError, ConfigStoreBuilder};
pub use config_store::{Config, ConfigStore, ResolvedLinterState};
pub use env::OxlintEnv;
pub use globals::{GlobalValue, OxlintGlobals};
pub use ignore_matcher::LintIgnoreMatcher;
pub use overrides::OxlintOverrides;
pub use oxlintrc::{OxlintOptions, Oxlintrc};
pub use plugins::LintPlugins;
pub use rules::{ESLintRule, OxlintRules, RuleConfig, normalize_rule_name};
pub use settings::{OxlintSettings, ReactVersion, jsdoc::JSDocPluginSettings};

pub use oxc_config::GlobSet;

use crate::config::external_plugins::ExternalPluginEntry;

#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
static NEXT_EXTERNAL_CONFIG_ID: AtomicU32 = AtomicU32::new(1);

#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
#[derive(Debug)]
pub struct ExternalConfigJsonCache {
    pub id: u32,
    pub settings_json: Result<String, String>,
    pub globals_json: Result<String, String>,
}

#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
#[derive(Debug, Default)]
pub struct CachedExternalConfigJson(OnceLock<ExternalConfigJsonCache>);

#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
impl Clone for CachedExternalConfigJson {
    fn clone(&self) -> Self {
        Self::default()
    }
}

#[derive(Debug, Default)]
pub struct ConfigFileMetadata {
    schema: Option<String>,
    ignore_patterns: Vec<String>,
}

#[derive(Debug, Default, Clone)]
pub struct LintConfig {
    pub(crate) plugins: LintPlugins,
    /// External JS plugin declarations.
    pub(crate) external_plugins: Option<Arc<FxHashSet<ExternalPluginEntry>>>,
    pub(crate) settings: OxlintSettings,
    /// Environments enable and disable collections of global variables.
    pub(crate) env: OxlintEnv,
    /// Enabled or disabled specific global variables.
    pub(crate) globals: OxlintGlobals,
    /// Absolute path to the configuration file (may be `None` if there is no file).
    pub(crate) path: Option<PathBuf>,
    /// Options for the linter.
    pub(crate) options: OxlintOptions,
    /// File-level metadata shared across per-file override results.
    pub(crate) metadata: Arc<ConfigFileMetadata>,
    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    pub(crate) external_json_cache: CachedExternalConfigJson,
}

#[cfg(all(target_pointer_width = "64", target_endian = "little"))]
impl LintConfig {
    pub(crate) fn external_json_cache(this: &Arc<Self>) -> &ExternalConfigJsonCache {
        this.external_json_cache.0.get_or_init(|| {
            let id = if Arc::strong_count(this) > 1 {
                NEXT_EXTERNAL_CONFIG_ID.fetch_add(1, Ordering::Relaxed)
            } else {
                0
            };
            let settings_json = match &this.settings.json {
                Some(json) => serde_json::to_string(json).map_err(|e| e.to_string()),
                None => Ok("{}".to_string()),
            };
            let globals_and_envs =
                crate::external_linter::GlobalsAndEnvs::from_parts(&this.globals, &this.env);
            let globals_json = serde_json::to_string(&globals_and_envs).map_err(|e| e.to_string());
            ExternalConfigJsonCache { id, settings_json, globals_json }
        })
    }
}

impl From<Oxlintrc> for LintConfig {
    fn from(config: Oxlintrc) -> Self {
        let Oxlintrc {
            schema,
            plugins,
            external_plugins,
            categories: _,
            rules: _,
            settings,
            env,
            globals,
            overrides: _,
            options,
            path,
            ignore_patterns,
            extends: _,
            extends_configs: _,
        } = config;
        Self {
            plugins: plugins.unwrap_or_default(),
            external_plugins: external_plugins.map(Arc::new),
            settings,
            env,
            globals,
            path: Some(path),
            options,
            metadata: Arc::new(ConfigFileMetadata { schema, ignore_patterns }),
            #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
            external_json_cache: CachedExternalConfigJson::default(),
        }
    }
}

#[cfg(test)]
mod test {
    use std::env;

    use rustc_hash::FxHashMap;
    use serde::Deserialize;

    use oxc_str::CompactStr;

    use super::Oxlintrc;
    use crate::{ExternalPluginStore, LintPlugins};

    #[test]
    fn test_from_file() {
        let fixture_path = env::current_dir().unwrap().join("fixtures/eslint_config.json");
        let config = Oxlintrc::from_file(&fixture_path).unwrap();
        assert!(!config.rules.is_empty());
        assert!(config.path.ends_with("fixtures/eslint_config.json"));
    }

    #[test]
    fn test_deserialize() {
        let config = Oxlintrc::deserialize(&serde_json::json!({
            "rules": {
                "no-console": "off",
                "no-debugger": 2,
                "no-bitwise": [
                    "error",
                    { "allow": ["~"] }
                ],
                "eqeqeq": [
                    "error",
                    "always", { "null": "ignore" }, "foo"
                ],
                "@typescript-eslint/ban-types": "error",
                "jsx-a11y/alt-text": "warn",
                "@next/next/noop": [1]
            },
            "settings": {
                "jsx-a11y": {
                    "polymorphicPropName": "role",
                    "components": {
                        "Link": "Anchor",
                        "Link2": "Anchor2"
                    }
                },
            },
            "env": { "browser": true, },
            "globals": { "foo": "readonly", }
        }));
        assert!(config.is_ok());

        let Oxlintrc { rules, settings, env, globals, .. } = config.unwrap();
        assert!(!rules.is_empty());
        assert_eq!(
            settings.jsx_a11y.polymorphic_prop_name.as_ref().map(CompactStr::as_str),
            Some("role")
        );
        assert_eq!(env.iter().count(), 1);
        assert!(globals.is_enabled("foo"));
        assert_eq!(globals.get("foo"), Some(&super::GlobalValue::Readonly));
    }

    #[test]
    fn test_deserialize_globals() {
        let config = Oxlintrc::deserialize(&serde_json::json!({
            "globals": {
                "foo": "readable",
                "bar": "writeable",
                "baz": "off",
                "qux": true,
                "quux": false,
                "corge": "readonly",
                "grault": "writable"
            }
        }));
        assert!(config.is_ok());

        let Oxlintrc { globals, .. } = config.unwrap();
        assert!(globals.is_enabled("foo"));
        assert!(globals.is_enabled("bar"));
        // Ensure they map to the correct variants
        assert_eq!(globals.get("foo"), Some(&super::GlobalValue::Readonly));
        assert_eq!(globals.get("bar"), Some(&super::GlobalValue::Writable));
        assert_eq!(globals.get("baz"), Some(&super::GlobalValue::Off));
        assert_eq!(globals.get("qux"), Some(&super::GlobalValue::Writable));
        assert_eq!(globals.get("quux"), Some(&super::GlobalValue::Readonly));
        assert_eq!(globals.get("corge"), Some(&super::GlobalValue::Readonly));
        assert_eq!(globals.get("grault"), Some(&super::GlobalValue::Writable));
    }

    #[test]
    fn test_vitest_rule_replace() {
        let fixture_path: std::path::PathBuf =
            env::current_dir().unwrap().join("fixtures/eslint_config_vitest_replace.json");
        let config = Oxlintrc::from_file(&fixture_path).unwrap();
        let mut set = FxHashMap::default();
        let mut external_rules_for_override = FxHashMap::default();
        let mut external_linter_store = ExternalPluginStore::default();
        config
            .rules
            .override_rules(
                &mut set,
                &mut external_rules_for_override,
                LintPlugins::all(),
                &mut external_linter_store,
            )
            .unwrap();

        let (rule, _) = set.into_iter().next().unwrap();
        assert_eq!(rule.name(), "valid-expect");
        assert_eq!(rule.plugin_name(), "vitest");
    }
}
