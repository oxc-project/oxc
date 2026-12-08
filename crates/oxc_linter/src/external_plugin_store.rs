use std::{
    borrow::Cow,
    fmt,
    path::{Path, PathBuf},
};

use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::SmallVec;

use oxc_index::{IndexVec, define_index_type, index_vec};
use serde::{Serialize, Serializer};

use crate::ExternalLinter;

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
            is_enabled,
        }
    }

    /// Returns `true` if external plugins are enabled.
    pub fn is_enabled(&self) -> bool {
        self.is_enabled
    }

    /// Returns `true` if no external plugins have been loaded.
    pub fn is_empty(&self) -> bool {
        self.plugins.is_empty()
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
        canonical_name: Option<String>,
        offset: usize,
        rule_names: Vec<String>,
    ) {
        let newly_inserted = self.registered_plugin_paths.insert(plugin_path);
        assert!(newly_inserted, "register_plugin: plugin already registered");

        let canonical_name = canonical_name
            .filter(|name| is_valid_directive_plugin_name(name) && *name != plugin_name);
        let plugin_id = self.plugins.push(ExternalPlugin {
            name: plugin_name.clone(),
            canonical_name,
            rules: FxHashMap::default(),
        });
        self.plugin_names.insert(plugin_name, plugin_id);

        assert!(
            offset == self.rules.len(),
            "register_plugin: received offset {}, but rule table is currently {} long",
            offset,
            self.rules.len()
        );

        for rule_name in rule_names {
            let directive_names = {
                let plugin = &self.plugins[plugin_id];
                let mut names = SmallVec::new();
                names.push(format!("{}/{rule_name}", plugin.name));
                if let Some(canonical_name) = &plugin.canonical_name {
                    names.push(format!("{canonical_name}/{rule_name}"));
                }
                names
            };
            let rule_id = self.rules.push(ExternalRule {
                name: rule_name.clone(),
                plugin_id,
                directive_names,
            });
            self.plugins[plugin_id].rules.insert(rule_name, rule_id);
        }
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

    /// Returns the names that disable directives can use for a rule: `plugin/rule`, and also
    /// `canonical/rule` if the plugin is loaded under an alias. For example, a directive can name
    /// the `no-v-html` rule of `eslint-plugin-vue` loaded as `vuejs` as `vuejs/no-v-html` or as
    /// `vue/no-v-html`, the name that ESLint configurations use.
    ///
    /// The name with the plugin's own name comes last, so the last name is the one to write in new
    /// disable comments.
    pub fn directive_rule_names(&self, external_rule_id: ExternalRuleId) -> &[String] {
        &self.rules[external_rule_id].directive_names
    }

    /// Returns the aliased JS plugin rule whose plugin's own name matches `plugin_name`.
    /// For example, returns `alias: "vuejs"` for `("vue", "no-v-html")` if `eslint-plugin-vue` is
    /// loaded as `vuejs`, or `alias: "react-x", rule_name: "dom/no-missing-button-type"` for
    /// `("@eslint-react/dom", "no-missing-button-type")` if `@eslint-react/eslint-plugin` is loaded
    /// as `react-x`.
    pub fn find_alias_of_rule<'a>(
        &'a self,
        plugin_name: &str,
        rule_name: &'a str,
    ) -> Option<AliasedRule<'a>> {
        self.plugins
            .iter()
            .find_map(|plugin| {
                let canonical_name = plugin.canonical_name.as_deref()?;
                (canonical_name == plugin_name && plugin.rules.contains_key(rule_name)).then_some(
                    AliasedRule {
                        alias: plugin.name.as_str(),
                        canonical_name,
                        rule_name: Cow::Borrowed(rule_name),
                    },
                )
            })
            .or_else(|| {
                let (scope, sub) = plugin_name.strip_prefix('@')?.split_once('/')?;
                let scope = &plugin_name[..=scope.len()];
                let scoped_rule = format!("{sub}/{rule_name}");
                self.plugins.iter().find_map(|plugin| {
                    let canonical_name = plugin.canonical_name.as_deref()?;
                    (canonical_name == scope && plugin.rules.contains_key(&scoped_rule)).then(
                        || AliasedRule {
                            alias: plugin.name.as_str(),
                            canonical_name,
                            rule_name: Cow::Owned(scoped_rule.clone()),
                        },
                    )
                })
            })
            .or_else(|| {
                let target = crate::config::unalias_plugin_prefix(plugin_name);
                self.plugins.iter().find_map(|plugin| {
                    let canonical_name = plugin.canonical_name.as_deref()?;
                    (crate::config::unalias_plugin_prefix(canonical_name) == target
                        && plugin.rules.contains_key(rule_name))
                    .then_some(AliasedRule {
                        alias: plugin.name.as_str(),
                        canonical_name,
                        rule_name: Cow::Borrowed(rule_name),
                    })
                })
            })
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
        serializer.collect_seq(self.0.options.iter().map(|(rule_id, _)| rule_id))
    }
}

struct ConfigSerOptions<'s>(&'s ExternalPluginStore);

impl Serialize for ConfigSerOptions<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.options.iter().map(|(_, options)| options))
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

#[derive(Debug, PartialEq, Eq)]
pub struct AliasedRule<'a> {
    pub alias: &'a str,
    pub canonical_name: &'a str,
    pub rule_name: Cow<'a, str>,
}

/// Returns `true` if `name` can appear before `/<rule>` as a single rule token in a disable
/// directive comment (see [`crate::disable_directives::DisableDirectivesBuilder`]).
pub fn is_valid_directive_plugin_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.contains("--")
        && !name.chars().any(|c| c.is_whitespace() || c == ',')
}

#[derive(Debug)]
struct ExternalPlugin {
    name: String,
    /// The plugin's own name, if the plugin is loaded under an alias and the name differs from the
    /// alias. For example, `vue` for `eslint-plugin-vue` loaded as `vuejs`.
    /// Disable directives can name the rules of the plugin with this name too.
    canonical_name: Option<String>,
    rules: FxHashMap<String, ExternalRuleId>,
}

#[derive(Debug)]
struct ExternalRule {
    name: String,
    plugin_id: ExternalPluginId,
    directive_names: SmallVec<[String; 2]>,
}

#[cfg(test)]
mod test_directive_rule_names {
    use std::{borrow::Cow, path::PathBuf};

    use super::{AliasedRule, ExternalPluginStore};

    #[test]
    fn an_alias_adds_the_name_of_the_plugin_itself() {
        let mut store = ExternalPluginStore::new(true);
        store.register_plugin(
            PathBuf::from("eslint-plugin-vue"),
            "vuejs".into(),
            Some("vue".into()),
            0,
            vec!["no-v-html".into()],
        );
        store.register_plugin(
            PathBuf::from("eslint-plugin-foo"),
            "foo".into(),
            Some("foo".into()),
            1,
            vec!["rule".into()],
        );
        store.register_plugin(
            PathBuf::from("@typescript-eslint/eslint-plugin"),
            "ts-eslint".into(),
            Some("@typescript-eslint".into()),
            2,
            vec!["naming-convention".into()],
        );
        store.register_plugin(
            PathBuf::from("@eslint-react/eslint-plugin"),
            "react-x".into(),
            Some("@eslint-react".into()),
            3,
            vec!["dom/no-missing-button-type".into()],
        );
        for (idx, bad_canonical) in
            ["", "Acme Internal Rules", "foo,bar", "foo--bar", "-foo"].into_iter().enumerate()
        {
            store.register_plugin(
                PathBuf::from(format!("bad-meta-{idx}")),
                format!("bad-{idx}"),
                Some(bad_canonical.into()),
                4 + idx,
                vec!["rule".into()],
            );
        }

        let vue_rule = store.lookup_rule_id("vuejs", "no-v-html").unwrap();
        assert_eq!(store.directive_rule_names(vue_rule), ["vuejs/no-v-html", "vue/no-v-html"]);
        // Without an alias, the plugin has one name.
        let foo_rule = store.lookup_rule_id("foo", "rule").unwrap();
        assert_eq!(store.directive_rule_names(foo_rule), ["foo/rule"]);
        for idx in 0..5 {
            let alias = format!("bad-{idx}");
            let rule_id = store.lookup_rule_id(&alias, "rule").unwrap();
            assert_eq!(store.directive_rule_names(rule_id), [format!("{alias}/rule")]);
        }

        assert_eq!(
            store.find_alias_of_rule("vue", "no-v-html"),
            Some(AliasedRule {
                alias: "vuejs",
                canonical_name: "vue",
                rule_name: Cow::Borrowed("no-v-html"),
            })
        );
        assert_eq!(store.find_alias_of_rule("vue", "no-v-for"), None);
        assert_eq!(store.find_alias_of_rule("foo", "rule"), None);
        assert_eq!(
            store.find_alias_of_rule("typescript", "naming-convention"),
            Some(AliasedRule {
                alias: "ts-eslint",
                canonical_name: "@typescript-eslint",
                rule_name: Cow::Borrowed("naming-convention"),
            })
        );
        assert_eq!(
            store.find_alias_of_rule("@eslint-react/dom", "no-missing-button-type"),
            Some(AliasedRule {
                alias: "react-x",
                canonical_name: "@eslint-react",
                rule_name: Cow::Owned("dom/no-missing-button-type".into()),
            })
        );
    }
}
