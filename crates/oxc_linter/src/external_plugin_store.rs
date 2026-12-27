use std::{
    fmt,
    path::{Path, PathBuf},
};

use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use oxc_index::{IndexVec, define_index_type, index_vec};
use serde::{Serialize, Serializer};

use crate::{ExternalLinter, LintPlugins, normalize_plugin_name};

/// Split a qualified external rule name (`plugin/rule` or `@scope/plugin/rule`) into `(plugin, rule)`.
pub fn split_external_rule_name(qualified: &str) -> Option<(&str, &str)> {
    let (plugin, rule) = if qualified.starts_with('@') {
        qualified.rsplit_once('/')
    } else {
        qualified.split_once('/')
    }?;
    if plugin.is_empty() || plugin == "@" || rule.is_empty() {
        return None;
    }
    Some((plugin, rule))
}

define_index_type! {
    pub struct ExternalPluginId = u32;
    MAX_INDEX = u32::MAX as usize;
}

define_index_type! {
    pub struct ExternalRuleId = u32;
    MAX_INDEX = u32::MAX as usize;
}

impl ExternalRuleId {
    /// Dummy value used in first element of `ExternalPluginStore::options`, which is a dummy
    pub const DUMMY: Self = Self::from_usize(0);
}

define_index_type! {
    pub struct ExternalOptionsId = u32;
    MAX_INDEX = u32::MAX as usize;
}

impl ExternalOptionsId {
    /// The value `0`.
    /// Used as the ID when a rule does not have options.
    pub const NONE: Self = Self::from_usize(0);
}

#[derive(Debug)]
pub struct ExternalPluginStore {
    registered_plugin_paths: FxHashSet<PathBuf>,

    plugins: IndexVec<ExternalPluginId, ExternalPlugin>,
    plugin_names: FxHashMap<String, ExternalPluginId>,
    rules: IndexVec<ExternalRuleId, ExternalRule>,
    /// Options for a rule, indexed by `ExternalOptionsId`.
    /// The rule ID is also stored, so that can merge options with the rule's default options on JS side.
    options: IndexVec<ExternalOptionsId, (ExternalRuleId, SmallVec<[serde_json::Value; 1]>)>,
    /// Number of rules registered from JS plugins (indexes into JS side `registeredRules`).
    js_rule_count: usize,
    /// Maps `ExternalOptionsId` to the compact index sent to the JS side (skipping tsgolint-only entries).
    /// Populated once by [`Self::finalize_js_options_map`] when [`crate::ConfigStore::new`] freezes the store.
    js_options_map: Box<[Option<u32>]>,
    /// Working directory used to lazily probe the type-aware linter for external rules.
    /// Cleared after the first probe.
    tsgolint_discovery_cwd: Option<PathBuf>,

    is_enabled: bool,
}

impl Default for ExternalPluginStore {
    fn default() -> Self {
        Self::new(true)
    }
}

impl ExternalPluginStore {
    pub fn new(is_enabled: bool) -> Self {
        let options = index_vec![(ExternalRuleId::DUMMY, SmallVec::new())];

        Self {
            registered_plugin_paths: FxHashSet::default(),
            plugins: IndexVec::default(),
            plugin_names: FxHashMap::default(),
            rules: IndexVec::default(),
            options,
            js_rule_count: 0,
            js_options_map: Box::new([]),
            tsgolint_discovery_cwd: None,
            is_enabled,
        }
    }

    /// Enable lazy discovery of external rules provided by the type-aware linter (`tsrs-lint`)
    /// when a configuration references a non-built-in rule.
    #[must_use]
    pub fn with_tsgolint_discovery(mut self, cwd: PathBuf) -> Self {
        self.tsgolint_discovery_cwd = Some(cwd);
        self
    }

    /// Probe the type-aware linter at most once for external rules and register them.
    pub(crate) fn discover_tsgolint_rules_once(&mut self) {
        if let Some(cwd) = self.tsgolint_discovery_cwd.take() {
            let rules = crate::TsGoLintState::discover_external_rules(&cwd);
            if !rules.is_empty() {
                self.register_tsgolint_rules(rules);
            }
        }
    }

    /// Build the compact JS-side options index map once all plugins and options are registered.
    pub(crate) fn finalize_js_options_map(&mut self) {
        let mut map = vec![None; self.options.len()];
        let mut next_js_index = 1u32;
        for (i, (rule_id, _)) in self.options.iter().enumerate().skip(1) {
            if self.rules.get(*rule_id).is_some_and(|rule| rule.js_rule_index.is_some()) {
                map[i] = Some(next_js_index);
                next_js_index += 1;
            }
        }
        self.js_options_map = map.into_boxed_slice();
    }

    /// Returns `true` if external plugins are enabled.
    pub fn is_enabled(&self) -> bool {
        self.is_enabled
    }

    /// Returns `true` if no external plugins have been loaded.
    pub fn is_empty(&self) -> bool {
        self.plugins.is_empty()
    }

    /// Returns `true` if any JS external plugin rules have been registered.
    pub fn has_js_rules(&self) -> bool {
        self.js_rule_count > 0
    }

    /// Returns `true` if the external rule is implemented natively by the type-aware linter.
    pub fn is_tsgolint_rule(&self, rule_id: ExternalRuleId) -> bool {
        self.rules.get(rule_id).is_some_and(|rule| rule.tsgolint_name.is_some())
    }

    /// Returns the qualified rule name reported by the type-aware linter, if any.
    pub(crate) fn tsgolint_rule_name(&self, rule_id: ExternalRuleId) -> Option<&str> {
        self.rules.get(rule_id).and_then(|rule| rule.tsgolint_name.as_deref())
    }

    /// Returns the JS-side rule index for this rule, if it is also backed by a JS plugin.
    pub fn js_rule_index(&self, rule_id: ExternalRuleId) -> Option<u32> {
        self.rules.get(rule_id).and_then(|rule| rule.js_rule_index)
    }

    /// Returns the compact JS-side options index corresponding to `options_id`.
    /// Must only be called after [`Self::finalize_js_options_map`] for a JS-backed rule or
    /// [`ExternalOptionsId::NONE`].
    pub(crate) fn js_options_id(&self, options_id: ExternalOptionsId) -> u32 {
        if options_id == ExternalOptionsId::NONE {
            return 0;
        }
        self.js_options_map.get(options_id.index()).copied().flatten().expect(
            "js_options_id called for non-JS options entry or before finalize_js_options_map",
        )
    }

    /// Register qualified `plugin/rule` names provided natively by the type-aware linter.
    pub fn register_tsgolint_rules(&mut self, rule_names: impl IntoIterator<Item = String>) {
        for qualified in rule_names {
            let Some((raw_plugin, rule_name)) = split_external_rule_name(&qualified) else {
                continue;
            };
            let plugin_name = normalize_plugin_name(raw_plugin).into_owned();
            if matches!(plugin_name.as_str(), "@next" | "@next/next")
                || LintPlugins::try_from(plugin_name.as_str()).is_ok()
            {
                continue;
            }
            let plugin_id = if let Some(&id) = self.plugin_names.get(&plugin_name) {
                id
            } else {
                let id = self.plugins.push(ExternalPlugin {
                    name: plugin_name.clone(),
                    rules: FxHashMap::default(),
                });
                self.plugin_names.insert(plugin_name, id);
                id
            };
            if let Some(&existing_id) = self.plugins[plugin_id].rules.get(rule_name) {
                self.rules[existing_id].tsgolint_name = Some(qualified.into_boxed_str());
            } else {
                let rule_name = rule_name.to_string();
                let rule_id = self.rules.push(ExternalRule {
                    name: rule_name.clone(),
                    plugin_id,
                    tsgolint_name: Some(qualified.into_boxed_str()),
                    js_rule_index: None,
                });
                self.plugins[plugin_id].rules.insert(rule_name, rule_id);
            }
        }
    }

    pub fn is_plugin_registered(&self, plugin_path: &Path) -> bool {
        self.registered_plugin_paths.contains(plugin_path)
    }

    /// Register plugin.
    ///
    /// # Panics
    /// Panics if:
    /// - Plugin at `plugin_path` is already registered.
    /// - `offset` does not equal the number of registered rules.
    pub fn register_plugin(
        &mut self,
        plugin_path: PathBuf,
        plugin_name: String,
        offset: usize,
        rule_names: Vec<String>,
    ) {
        let newly_inserted = self.registered_plugin_paths.insert(plugin_path);
        assert!(newly_inserted, "register_plugin: plugin already registered");

        let plugin_id = if let Some(&id) = self.plugin_names.get(&plugin_name) {
            id
        } else {
            let id = self
                .plugins
                .push(ExternalPlugin { name: plugin_name.clone(), rules: FxHashMap::default() });
            self.plugin_names.insert(plugin_name, id);
            id
        };

        assert!(
            offset == self.js_rule_count,
            "register_plugin: received offset {}, but JS rule table is currently {} long",
            offset,
            self.js_rule_count
        );

        let count = rule_names.len();
        for (i, rule_name) in rule_names.into_iter().enumerate() {
            let js_idx = u32::try_from(offset + i).expect("JS rule index exceeds u32::MAX");
            if let Some(&existing_id) = self.plugins[plugin_id].rules.get(&rule_name) {
                self.rules[existing_id].js_rule_index = Some(js_idx);
            } else {
                let rule_id = self.rules.push(ExternalRule {
                    name: rule_name.clone(),
                    plugin_id,
                    tsgolint_name: None,
                    js_rule_index: Some(js_idx),
                });
                self.plugins[plugin_id].rules.insert(rule_name, rule_id);
            }
        }
        self.js_rule_count += count;
    }

    /// # Errors
    /// Returns an error if the plugin, or rule could not be found
    pub fn lookup_rule_id(
        &self,
        plugin_name: &str,
        rule_name: &str,
    ) -> Result<ExternalRuleId, ExternalRuleLookupError> {
        let plugin_id = *self.plugin_names.get(plugin_name).ok_or_else(|| {
            ExternalRuleLookupError::PluginNotFound { plugin: plugin_name.to_string() }
        })?;

        self.plugins[plugin_id].rules.get(rule_name).copied().ok_or_else(|| {
            ExternalRuleLookupError::RuleNotFound {
                plugin: plugin_name.to_string(),
                rule: rule_name.to_string(),
            }
        })
    }

    pub fn resolve_plugin_rule_names(
        &self,
        external_rule_id: ExternalRuleId,
    ) -> (/* plugin name */ &str, /* rule name */ &str) {
        let external_rule = &self.rules[external_rule_id];
        let plugin = &self.plugins[external_rule.plugin_id];
        (&plugin.name, &external_rule.name)
    }

    pub(crate) fn resolve_rule_options(
        &self,
        options_id: ExternalOptionsId,
    ) -> &[serde_json::Value] {
        &self.options[options_id].1
    }

    /// Add options to the store and return its [`ExternalOptionsId`].
    /// If `options` is empty, returns [`ExternalOptionsId::NONE`] without adding to the store.
    pub fn add_options(
        &mut self,
        rule_id: ExternalRuleId,
        options: &SmallVec<[serde_json::Value; 1]>,
    ) -> ExternalOptionsId {
        if options.is_empty() {
            ExternalOptionsId::NONE
        } else {
            self.options.push((rule_id, options.clone()))
        }
    }

    /// Send options to JS side.
    ///
    /// # Errors
    /// Returns an error if serialization of rule options fails.
    pub fn setup_rule_configs(
        &self,
        cwd: String,
        workspace_uri: Option<&str>,
        external_linter: &ExternalLinter,
    ) -> Result<(), String> {
        let json = serde_json::to_string(&ConfigSer::new(cwd, workspace_uri, self));
        match json {
            Ok(options_json) => (external_linter.setup_rule_configs)(options_json),
            Err(err) => Err(format!("Failed to serialize external plugin options: {err}")),
        }
    }
}

/// Wrapper struct for serializing options.
///
/// Splits rule IDs and options into separate arrays, without collecting into intermediate `Vec`s.
///
/// Input (`ExternalPluginStore::options`):
/// ```ignore
/// [
///   (rule_id1, [option_1a, option_1b]),
///   (rule_id2, [option_2a, option_2b]),
///   ...
/// ]
/// ```
///
/// Output JSON:
/// ```json
/// {
///   "ruleIds": [rule_id1, rule_id2, ...],
///   "options": [
///     [option_1a, option_1b],
///     [option_2a, option_2b],
///     ...
///   ],
/// }
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ConfigSer<'s> {
    cwd: String,
    workspace_uri: Option<&'s str>,
    rule_ids: ConfigSerRuleIds<'s>,
    options: ConfigSerOptions<'s>,
}

impl<'s> ConfigSer<'s> {
    fn new(
        cwd: String,
        workspace_uri: Option<&'s str>,
        external_plugin_store: &'s ExternalPluginStore,
    ) -> Self {
        Self {
            cwd,
            workspace_uri,
            rule_ids: ConfigSerRuleIds(external_plugin_store),
            options: ConfigSerOptions(external_plugin_store),
        }
    }
}

struct ConfigSerRuleIds<'s>(&'s ExternalPluginStore);

impl Serialize for ConfigSerRuleIds<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.options.iter().enumerate().filter_map(|(i, (rule_id, _))| {
            if i == 0 { Some(0u32) } else { self.0.rules[*rule_id].js_rule_index }
        }))
    }
}

struct ConfigSerOptions<'s>(&'s ExternalPluginStore);

impl Serialize for ConfigSerOptions<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.options.iter().enumerate().filter_map(
            |(i, (rule_id, options))| {
                if i == 0 || self.0.rules[*rule_id].js_rule_index.is_some() {
                    Some(options.as_slice())
                } else {
                    None
                }
            },
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExternalRuleLookupError {
    PluginNotFound { plugin: String },
    RuleNotFound { plugin: String, rule: String },
}

impl fmt::Display for ExternalRuleLookupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExternalRuleLookupError::PluginNotFound { plugin } => {
                write!(f, "Plugin '{plugin}' not found")
            }
            ExternalRuleLookupError::RuleNotFound { plugin, rule } => {
                write!(f, "Rule '{rule}' not found in plugin '{plugin}'")
            }
        }
    }
}

impl std::error::Error for ExternalRuleLookupError {}

#[derive(Debug)]
struct ExternalPlugin {
    name: String,
    rules: FxHashMap<String, ExternalRuleId>,
}

#[derive(Debug)]
struct ExternalRule {
    name: String,
    plugin_id: ExternalPluginId,
    tsgolint_name: Option<Box<str>>,
    js_rule_index: Option<u32>,
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use smallvec::smallvec;

    use super::{ConfigSer, ExternalOptionsId, ExternalPluginStore, split_external_rule_name};

    #[test]
    fn test_split_external_rule_name() {
        assert_eq!(split_external_rule_name("custom/no-foo"), Some(("custom", "no-foo")));
        assert_eq!(split_external_rule_name("@scope/pkg/no-bar"), Some(("@scope/pkg", "no-bar")));
        assert_eq!(split_external_rule_name("@scope/no-bar"), Some(("@scope", "no-bar")));
        assert_eq!(split_external_rule_name("unqualified"), None);
        assert_eq!(split_external_rule_name("/no-foo"), None);
        assert_eq!(split_external_rule_name("custom/"), None);
        assert_eq!(split_external_rule_name("@/no-foo"), None);
    }

    #[test]
    fn test_register_tsgolint_rules_and_js_coexistence() {
        let mut store = ExternalPluginStore::new(true);
        store.register_tsgolint_rules([
            "custom/native-only".to_string(),
            "custom/both".to_string(),
            "@scope/eslint-plugin-pkg/scoped-rule".to_string(),
            "typescript/no-floating-promises".to_string(),
            "@next/no-builtin-alias".to_string(),
            "@next/next/no-builtin-alias".to_string(),
            "malformed".to_string(),
        ]);

        assert!(!store.has_js_rules());
        assert!(store.lookup_rule_id("typescript", "no-floating-promises").is_err());
        assert!(store.lookup_rule_id("@next", "no-builtin-alias").is_err());
        assert!(store.lookup_rule_id("@next/next", "no-builtin-alias").is_err());

        let native_id = store.lookup_rule_id("custom", "native-only").unwrap();
        let both_id = store.lookup_rule_id("custom", "both").unwrap();
        let scoped_id = store.lookup_rule_id("@scope/pkg", "scoped-rule").unwrap();
        assert_eq!(store.tsgolint_rule_name(native_id), Some("custom/native-only"));
        assert_eq!(
            store.tsgolint_rule_name(scoped_id),
            Some("@scope/eslint-plugin-pkg/scoped-rule")
        );
        assert_eq!(store.js_rule_index(native_id), None);
        assert_eq!(store.js_rule_index(both_id), None);

        store.register_plugin(
            PathBuf::from("/plugins/custom.js"),
            "custom".to_string(),
            0,
            vec!["both".to_string(), "js-only".to_string()],
        );
        assert!(store.has_js_rules());
        assert_eq!(store.js_rule_index(native_id), None);
        assert_eq!(store.js_rule_index(both_id), Some(0));
        let js_only_id = store.lookup_rule_id("custom", "js-only").unwrap();
        assert_eq!(store.js_rule_index(js_only_id), Some(1));
        assert!(!store.is_tsgolint_rule(js_only_id));
    }

    #[test]
    fn test_config_ser_skips_tsgolint_only_options_and_compacts_js_indices() {
        let mut store = ExternalPluginStore::new(true);
        store.register_tsgolint_rules(["custom/native-only".to_string()]);
        store.register_plugin(
            PathBuf::from("/plugins/js.js"),
            "js".to_string(),
            0,
            vec!["no-bar".to_string(), "no-baz".to_string()],
        );

        let native_id = store.lookup_rule_id("custom", "native-only").unwrap();
        let bar_id = store.lookup_rule_id("js", "no-bar").unwrap();
        let baz_id = store.lookup_rule_id("js", "no-baz").unwrap();

        let _native_opts = store.add_options(native_id, &smallvec![serde_json::json!({"a": 1})]);
        let bar_opts = store.add_options(bar_id, &smallvec![serde_json::json!({"b": 2})]);
        let baz_opts = store.add_options(baz_id, &smallvec![serde_json::json!({"c": 3})]);
        store.finalize_js_options_map();

        let serialized: serde_json::Value =
            serde_json::to_value(ConfigSer::new("/cwd".to_string(), None, &store)).unwrap();
        assert_eq!(serialized["ruleIds"], serde_json::json!([0, 0, 1]));
        assert_eq!(serialized["options"], serde_json::json!([[], [{"b": 2}], [{"c": 3}]]));

        assert_eq!(store.js_options_id(ExternalOptionsId::NONE), 0);
        assert_eq!(store.js_options_id(bar_opts), 1);
        assert_eq!(store.js_options_id(baz_opts), 2);
    }
}
