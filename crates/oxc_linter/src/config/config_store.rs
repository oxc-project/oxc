use std::{
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

use rustc_hash::{FxHashMap, FxHashSet};

use crate::{
    AllowWarnDeny,
    external_plugin_store::{ExternalOptionsId, ExternalPluginStore, ExternalRuleId},
    rules::{RULES, RuleEnum},
    utils::ReactCompilerEnvOptions,
};

use super::{
    ConfigFileMetadata, GlobSet, LintConfig, LintPlugins, OxlintEnv, OxlintGlobals,
    OxlintOverrides, OxlintRules, Oxlintrc, RuleConfig, categories::OxlintCategories,
    external_plugins::ExternalPluginEntry, overrides::OxlintOverride,
};

// TODO: support `categories` et. al. in overrides.
#[derive(Debug, Clone)]
pub struct ResolvedLinterState {
    // TODO: Arc + Vec -> SyncVec? It would save a pointer dereference.
    pub rules: Arc<[(RuleEnum, RuleConfig)]>,
    pub config: Arc<LintConfig>,

    pub external_rules: Arc<[(ExternalRuleId, ExternalOptionsId, AllowWarnDeny)]>,
    /// Precomputed shared React Compiler environment additions for `rules`,
    /// avoiding per-file rule scans and option clones in `Linter::run`.
    pub(crate) react_compiler_env_options: Arc<ReactCompilerEnvOptions>,
}

#[derive(Debug, Default, Clone)]
pub struct ResolvedOxlintOverrides(Vec<ResolvedOxlintOverride>);

impl ResolvedOxlintOverrides {
    pub(crate) fn new(overrides: Vec<ResolvedOxlintOverride>) -> Self {
        Self(overrides)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn iter(&self) -> std::slice::Iter<'_, ResolvedOxlintOverride> {
        self.0.iter()
    }
}

#[derive(Debug, Clone)]
pub struct ResolvedOxlintOverride {
    pub files: GlobSet,
    pub exclude_files: GlobSet,
    pub env: Option<OxlintEnv>,
    pub globals: Option<OxlintGlobals>,
    pub plugins: Option<LintPlugins>,
    pub external_plugins: Option<FxHashSet<ExternalPluginEntry>>,
    pub rules: ResolvedOxlintOverrideRules,
}

#[derive(Debug, Clone)]
pub struct ResolvedOxlintOverrideRules {
    pub(crate) builtin_rules: Vec<(RuleEnum, RuleConfig)>,
    pub(crate) external_rules: Vec<(ExternalRuleId, ExternalOptionsId, AllowWarnDeny)>,
}

#[derive(Debug, Clone)]
pub struct Config {
    /// The basic linter state for this configuration.
    /// For files that match no overrides, this lint config will be used.
    pub(crate) base: ResolvedLinterState,

    /// Used as the base config for applying overrides
    /// NOTE: `AllowWarnDeny::Allow` should exist here to allow us to correctly
    ///       keep a rule disabled when an override is applied with a different plugin set
    pub(crate) base_rules: Vec<(RuleEnum, RuleConfig)>,

    /// Categories specified at the root. This is used to resolve which rules
    /// should be enabled when a different plugin is enabled as part of an override.
    pub(crate) categories: OxlintCategories,

    /// An optional set of overrides to apply to the base state depending on the file being linted.
    pub(crate) overrides: ResolvedOxlintOverrides,

    /// Cache only single matches so the number of cached states is bounded by the
    /// number of overrides, even when many file patterns overlap.
    single_override_states: Box<[OnceLock<ResolvedLinterState>]>,
}

impl Config {
    fn builtin_rule_plugins(plugins: LintPlugins) -> LintPlugins {
        plugins
    }

    pub fn new(
        rules: Vec<(RuleEnum, RuleConfig)>,
        mut external_rules: Vec<(ExternalRuleId, ExternalOptionsId, AllowWarnDeny)>,
        categories: OxlintCategories,
        config: LintConfig,
        overrides: ResolvedOxlintOverrides,
    ) -> Self {
        let active_rules: Arc<[(RuleEnum, RuleConfig)]> = Arc::from(
            rules
                .iter()
                .filter(|(_, config)| config.severity.is_warn_deny())
                .cloned()
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        );
        let react_compiler_env_options =
            Arc::new(ReactCompilerEnvOptions::from_rules(&active_rules));
        Config {
            base: ResolvedLinterState {
                rules: active_rules,
                config: Arc::new(config),
                external_rules: Arc::from({
                    external_rules.retain(|(_, _, sev)| sev.is_warn_deny());
                    external_rules.into_boxed_slice()
                }),
                react_compiler_env_options,
            },
            base_rules: rules,
            categories,
            single_override_states: overrides.iter().map(|_| OnceLock::new()).collect(),
            overrides,
        }
    }

    pub fn plugins(&self) -> LintPlugins {
        self.base.config.plugins
    }

    pub fn rules(&self) -> &Arc<[(RuleEnum, RuleConfig)]> {
        &self.base.rules
    }

    /// `options.typeAware` as declared by this config, after `extends` has been resolved.
    ///
    /// Only this config decides for the files it governs: an option left unset takes its default
    /// rather than the root config's value, so a file is linted the same way whichever directory
    /// the editor or the CLI was started from. Share the option through `extends`.
    pub fn type_aware(&self) -> Option<bool> {
        self.base.config.options.type_aware
    }

    /// `options.typeCheck` as declared by this config, after `extends` has been resolved.
    pub fn type_check(&self) -> Option<bool> {
        self.base.config.options.type_check
    }

    /// Absolute path of the configuration file this config was built from, if there was one.
    ///
    /// A config built from a default [`Oxlintrc`] carries an empty path, which is reported as
    /// `None` here just as `Oxlintrc::dir` reports no directory for it.
    pub fn path(&self) -> Option<&Path> {
        self.base.config.path.as_deref().filter(|path| !path.as_os_str().is_empty())
    }

    pub fn number_of_rules(&self) -> usize {
        self.base.rules.len()
    }

    /// Serializes the built configuration, including resolved categories and retained file metadata.
    ///
    /// # Panics
    /// Panics if the configuration cannot be serialized as JSON.
    pub fn to_config_file(&self, external_plugin_store: &ExternalPluginStore) -> String {
        let LintConfig {
            plugins,
            external_plugins,
            settings,
            env,
            globals,
            path,
            options,
            metadata,
        } = self.base.config.as_ref();
        let ConfigFileMetadata { schema, ignore_patterns } = metadata.as_ref();
        let mut overrides = OxlintOverrides::default();
        overrides.extend(self.overrides.iter().map(|override_config| OxlintOverride {
            files: override_config.files.clone(),
            exclude_files: override_config.exclude_files.clone(),
            env: override_config.env.clone(),
            globals: override_config.globals.clone(),
            plugins: override_config.plugins,
            external_plugins: override_config.external_plugins.clone(),
            rules: OxlintRules::from_resolved(
                &override_config.rules.builtin_rules,
                &override_config.rules.external_rules,
                external_plugin_store,
            ),
        }));
        let oxlintrc = Oxlintrc {
            schema: schema.clone(),
            plugins: Some(*plugins),
            external_plugins: external_plugins.as_deref().cloned(),
            categories: self.categories.clone(),
            rules: OxlintRules::from_resolved(
                &self.base_rules,
                &self.base.external_rules,
                external_plugin_store,
            ),
            settings: settings.clone(),
            env: env.clone(),
            globals: globals.clone(),
            overrides,
            options: options.clone(),
            path: path.clone().unwrap_or_default(),
            ignore_patterns: ignore_patterns.clone(),
            extends: Vec::new(),
            extends_configs: Vec::new(),
        };
        serde_json::to_string_pretty(&oxlintrc).unwrap()
    }

    pub fn apply_overrides(&self, path: &Path) -> ResolvedLinterState {
        if self.overrides.is_empty() {
            return self.base.clone();
        }

        let relative_path = self
            .base
            .config
            .path
            .as_ref()
            .and_then(|config_path| {
                config_path.parent().map(|parent| path.strip_prefix(parent).unwrap_or(path))
            })
            .unwrap_or(path);

        let path = relative_path.to_string_lossy();
        let path = path.as_ref();
        let mut matching = self.overrides.iter().enumerate().filter(|(_, config)| {
            config.files.is_match(path) && !config.exclude_files.is_match(path)
        });
        let Some((index, first)) = matching.next() else {
            return self.base.clone();
        };
        let mut remaining = matching.map(|(_, config)| config).peekable();
        let single = remaining.peek().is_none();
        let resolve = || self.resolve_overrides(std::iter::once(first).chain(remaining));
        if single {
            self.single_override_states[index].get_or_init(resolve).clone()
        } else {
            resolve()
        }
    }

    fn resolve_overrides<'a>(
        &self,
        overrides_to_apply: impl Iterator<Item = &'a ResolvedOxlintOverride> + Clone,
    ) -> ResolvedLinterState {
        let mut env = self.base.config.env.clone();
        let mut globals = self.base.config.globals.clone();
        let mut plugins = self.base.config.plugins;
        let settings = self.base.config.settings.clone();

        for override_config in overrides_to_apply.clone() {
            if let Some(override_plugins) = override_config.plugins {
                plugins |= override_plugins;
            }
        }

        let builtin_rule_plugins = Self::builtin_rule_plugins(plugins);
        let mut rules = self
            .base_rules
            .iter()
            .filter(|(rule, _)| {
                LintPlugins::try_from(rule.plugin_name())
                    .is_ok_and(|plugin| builtin_rule_plugins.contains(plugin))
            })
            .cloned()
            .collect::<FxHashMap<_, _>>();

        // Build this only if an override adds a plugin whose category rules need applying.
        let mut all_rules: Option<Vec<RuleEnum>> = None;

        let mut external_rules = self
            .base
            .external_rules
            .iter()
            .map(|&(rule_id, options_id, severity)| (rule_id, (options_id, severity)))
            .collect::<FxHashMap<_, _>>();

        // Track which plugins have already had their category rules applied.
        // Start with the root plugins since they already have categories applied in base_rules.
        let mut configured_plugins = self.base.config.plugins;

        for override_config in overrides_to_apply {
            if let Some(override_plugins) = override_config.plugins
                && override_plugins != plugins
            {
                // Only apply categories to plugins that:
                // 1. Are in the current accumulated plugin set
                // 2. Have NOT been configured yet (not in root or previous overrides)
                let unconfigured_plugins = plugins & !configured_plugins;

                if !unconfigured_plugins.is_empty() {
                    let all_rules = all_rules.get_or_insert_with(|| {
                        RULES
                            .iter()
                            .filter(|rule| {
                                LintPlugins::try_from(rule.plugin_name())
                                    .is_ok_and(|plugin| builtin_rule_plugins.contains(plugin))
                            })
                            .cloned()
                            .collect::<Vec<_>>()
                    });
                    for (rule, severity) in all_rules.iter().filter_map(|rule| {
                        let rule_plugin = LintPlugins::try_from(rule.plugin_name())
                            .unwrap_or(LintPlugins::empty());
                        // Only apply categories to rules from unconfigured plugins
                        if !rule_plugin.is_empty() && unconfigured_plugins.contains(rule_plugin) {
                            self.categories
                                .get(&rule.category())
                                .map(|severity| (rule.clone(), severity))
                        } else {
                            None
                        }
                    }) {
                        rules.entry(rule).or_insert_with(|| RuleConfig::new(*severity));
                    }
                    configured_plugins |= unconfigured_plugins;
                }
            }

            for (rule, config) in &override_config.rules.builtin_rules {
                if config.severity == AllowWarnDeny::Allow {
                    rules.remove(rule);
                } else {
                    let _ = rules.remove(rule);
                    rules.insert(rule.clone(), config.clone());
                }
            }

            for (external_rule_id, options_id, severity) in &override_config.rules.external_rules {
                external_rules.insert(*external_rule_id, (*options_id, *severity));
            }

            if let Some(override_env) = &override_config.env {
                override_env.override_envs(&mut env);
            }

            if let Some(override_globals) = &override_config.globals {
                override_globals.override_globals(&mut globals);
            }
        }

        let config: Arc<LintConfig> = if plugins == self.base.config.plugins
            && env == self.base.config.env
            && globals == self.base.config.globals
            && settings == self.base.config.settings
        {
            Arc::clone(&self.base.config)
        } else {
            let mut config = (*self.base.config).clone();

            config.plugins = plugins;
            config.env = env;
            config.globals = globals;
            config.settings = settings;
            Arc::new(config)
        };

        let rules = rules
            .into_iter()
            .filter(|(_, config)| config.severity.is_warn_deny())
            .collect::<Vec<_>>();

        let external_rules = external_rules
            .into_iter()
            .filter(|(_, (_, severity))| severity.is_warn_deny())
            .map(|(rule_id, (options_id, severity))| (rule_id, options_id, severity))
            .collect::<Vec<_>>();

        let react_compiler_env_options = Arc::new(ReactCompilerEnvOptions::from_rules(&rules));
        ResolvedLinterState {
            rules: Arc::from(rules.into_boxed_slice()),
            config,
            external_rules: Arc::from(external_rules.into_boxed_slice()),
            react_compiler_env_options,
        }
    }
}

/// Stores the configuration state for the linter including:
/// 1. the root configuration (base)
/// 2. any nested configurations (`nested_configs`)
///
/// If an explicit config has been provided `-c config.json`, then `nested_configs` will be empty
#[derive(Debug, Clone)]
pub struct ConfigStore {
    base: Config,
    nested_configs: FxHashMap<PathBuf, Config>,
    external_plugin_store: Arc<ExternalPluginStore>,
}

impl ConfigStore {
    pub fn new(
        base_config: Config,
        nested_configs: FxHashMap<PathBuf, Config>,
        external_plugin_store: ExternalPluginStore,
    ) -> Self {
        Self {
            base: base_config,
            nested_configs,
            external_plugin_store: Arc::new(external_plugin_store),
        }
    }

    /// Serializes the built root configuration.
    ///
    /// # Panics
    /// Panics if the configuration cannot be serialized as JSON.
    pub fn to_config_file(&self) -> String {
        self.base.to_config_file(&self.external_plugin_store)
    }

    /// Returns the total number of rules, inclusive of JS Plugin rules and overrides, optionally filtering out tsgolint rules if type_aware_enabled is false.
    pub fn number_of_rules(&self, type_aware_enabled: bool) -> Option<usize> {
        // If there are nested configs the number of rules may vary per-file, so return `None`.
        if !self.nested_configs.is_empty() {
            return None;
        }

        let mut builtin_rules = if type_aware_enabled {
            self.base.base.rules.iter().map(|(rule, _)| rule.clone()).collect::<FxHashSet<_>>()
        } else {
            self.base
                .base
                .rules
                .iter()
                .filter(|(rule, _)| !rule.is_tsgolint_rule())
                .map(|(rule, _)| rule.clone())
                .collect::<FxHashSet<_>>()
        };

        let mut external_rules = self
            .base
            .base
            .external_rules
            .iter()
            .map(|(rule_id, _, _)| *rule_id)
            .collect::<FxHashSet<_>>();

        for override_config in self.base.overrides.iter() {
            for (rule, config) in &override_config.rules.builtin_rules {
                if !config.severity.is_warn_deny() {
                    continue;
                }
                if !type_aware_enabled && rule.is_tsgolint_rule() {
                    continue;
                }
                builtin_rules.insert(rule.clone());
            }

            for (rule_id, _, severity) in &override_config.rules.external_rules {
                if severity.is_warn_deny() {
                    external_rules.insert(*rule_id);
                }
            }
        }

        Some(builtin_rules.len() + external_rules.len())
    }

    pub fn rules(&self) -> &Arc<[(RuleEnum, RuleConfig)]> {
        &self.base.base.rules
    }

    pub fn plugins(&self) -> LintPlugins {
        self.base.base.config.plugins
    }

    /// Whether type-aware linting is enabled by *any* config, root or nested.
    ///
    /// This only decides whether `tsgolint` has to be started at all. Whether a specific file is
    /// linted with type-aware rules is decided by the config which governs it.
    pub fn type_aware_enabled(&self) -> bool {
        self.base.base.config.options.type_aware.unwrap_or(false)
            || self
                .nested_configs
                .values()
                .any(|config| config.base.config.options.type_aware == Some(true))
    }

    /// Whether any config, root or nested, sets `reportUnusedDisableDirectives` to a severity
    /// which reports unused directives.
    pub(crate) fn any_reports_unused_disable_directives(&self) -> bool {
        std::iter::once(&self.base).chain(self.nested_configs.values()).any(|config| {
            config
                .base
                .config
                .options
                .report_unused_disable_directives
                .is_some_and(AllowWarnDeny::is_warn_deny)
        })
    }

    /// Whether any config, root or nested, enables `typeCheck`.
    ///
    /// `typeCheck` only applies to the files linted with type-aware rules, so a run where this
    /// holds, but no config or flag enables type-aware linting, type-checks nothing.
    pub fn type_check_enabled(&self) -> bool {
        self.base.base.config.options.type_check.unwrap_or(false)
            || self
                .nested_configs
                .values()
                .any(|config| config.base.config.options.type_check == Some(true))
    }

    /// The configs which enable `typeCheck`, root first, then the nested ones in path order, by
    /// file path. `None` for a config without a file.
    pub fn type_check_config_paths(&self) -> Vec<Option<&Path>> {
        let mut nested: Vec<_> = self
            .nested_configs
            .values()
            .filter(|config| config.type_check() == Some(true))
            .map(Config::path)
            .collect();
        nested.sort_unstable();
        std::iter::once(&self.base)
            .filter(|config| config.type_check() == Some(true))
            .map(Config::path)
            .chain(nested)
            .collect()
    }

    /// Whether warnings should produce a non-zero exit code.
    pub fn deny_warnings(&self) -> bool {
        self.base.base.config.options.deny_warnings.unwrap_or(false)
    }

    /// Max warnings configured in the root config.
    pub fn max_warnings(&self) -> Option<usize> {
        self.base.base.config.options.max_warnings
    }

    pub(crate) fn get_related_config(&self, path: &Path) -> &Config {
        if self.nested_configs.is_empty() {
            &self.base
        } else if let Some(config) = self.get_nearest_config(path) {
            config
        } else {
            &self.base
        }
    }

    /// The rules and the config which apply to `path`, overrides included.
    ///
    /// Within this crate, the linter and `tsgolint` look the governing config up themselves
    /// (`get_related_config`, then [`Config::apply_overrides`]), to share that lookup with the
    /// other per-file options they read from it.
    pub fn resolve(&self, path: &Path) -> ResolvedLinterState {
        Config::apply_overrides(self.get_related_config(path), path)
    }

    fn get_nearest_config(&self, path: &Path) -> Option<&Config> {
        // TODO(perf): should we cache the computed nearest config for every directory,
        // so we don't have to recompute it for every file?
        let mut current = path.parent();
        while let Some(dir) = current {
            if let Some(config) = self.nested_configs.get(dir) {
                return Some(config);
            }
            current = dir.parent();
        }
        None
    }

    #[cfg(all(target_pointer_width = "64", target_endian = "little"))]
    pub(crate) fn resolve_plugin_rule_names(
        &self,
        external_rule_id: ExternalRuleId,
    ) -> (/* plugin name */ &str, /* rule name */ &str) {
        self.external_plugin_store.resolve_plugin_rule_names(external_rule_id)
    }

    pub fn external_plugin_store(&self) -> &ExternalPluginStore {
        &self.external_plugin_store
    }
}

#[cfg(test)]
impl ConfigStore {
    /// A store whose root config is the `.oxlintrc.json` content `root`, with one nested config
    /// per `(directory, .oxlintrc.json content)` of `nested`.
    pub(crate) fn from_oxlintrc_json(
        root: serde_json::Value,
        nested: impl IntoIterator<Item = (PathBuf, serde_json::Value)>,
    ) -> Self {
        let mut external_plugin_store = ExternalPluginStore::default();
        let mut build = |json: serde_json::Value| {
            let oxlintrc = serde_json::from_value(json).unwrap();
            super::ConfigStoreBuilder::from_oxlintrc(
                false,
                oxlintrc,
                None,
                &mut external_plugin_store,
                None,
            )
            .unwrap()
            .build(&mut external_plugin_store)
            .unwrap()
        };
        let root = build(root);
        let nested = nested.into_iter().map(|(dir, json)| (dir, build(json))).collect();
        Self::new(root, nested, external_plugin_store)
    }
}

#[cfg(test)]
mod test {
    use std::{
        path::{Path, PathBuf},
        str::FromStr,
        sync::Arc,
    };

    use rustc_hash::FxHashMap;
    use serde_json::{Value, json};
    use smallvec::SmallVec;

    use super::{ConfigStore, ExternalRuleId, ResolvedOxlintOverrides};
    use crate::{
        AllowWarnDeny, ExternalOptionsId, ExternalPluginStore, LintPlugins, RuleCategory,
        RuleConfig, RuleEnum,
        config::{
            ConfigStoreBuilder, GlobSet, LintConfig, OxlintEnv, OxlintGlobals, OxlintSettings,
            categories::OxlintCategories,
            config_store::{Config, ResolvedOxlintOverride, ResolvedOxlintOverrideRules},
            oxlintrc::{OxlintOptions, Oxlintrc},
        },
        rule::Rule,
        rules::{
            EslintAccessorPairs, EslintCurly, EslintNoUnusedVars, ReactJsxFilenameExtension,
            TypescriptNoExplicitAny, TypescriptNoMisusedPromises,
        },
    };

    macro_rules! from_json {
        ($json:tt) => {
            serde_json::from_value(serde_json::json!($json)).unwrap()
        };
    }

    #[expect(clippy::default_trait_access)]
    fn no_explicit_any() -> (RuleEnum, RuleConfig) {
        (
            RuleEnum::TypescriptNoExplicitAny(Default::default()),
            RuleConfig::new(AllowWarnDeny::Warn),
        )
    }

    /// an empty ruleset is a no-op
    #[test]
    fn test_no_rules() {
        let base_rules = vec![no_explicit_any()];
        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            env: None,
            files: GlobSet::new(vec!["*.test.{ts,tsx}"]),
            exclude_files: GlobSet::default(),
            plugins: None,
            globals: None,
            rules: ResolvedOxlintOverrideRules { builtin_rules: vec![], external_rules: vec![] },
        }]);
        let store = ConfigStore::new(
            Config::new(
                base_rules,
                vec![],
                OxlintCategories::default(),
                LintConfig::default(),
                overrides,
            ),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );

        let rules_for_source_file = store.resolve("App.tsx".as_ref());
        let rules_for_test_file = store.resolve("App.test.tsx".as_ref());

        assert_eq!(rules_for_source_file.rules.len(), 1);
        assert_eq!(rules_for_test_file.rules.len(), 1);
        assert_eq!(rules_for_test_file.rules[0].0.id(), rules_for_source_file.rules[0].0.id());
    }

    /// adding plugins but no rules is a no-op
    #[test]
    fn test_no_rules_and_new_plugins() {
        let base_rules = vec![no_explicit_any()];
        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            env: None,
            files: GlobSet::new(vec!["*.test.{ts,tsx}"]),
            exclude_files: GlobSet::default(),
            plugins: Some(
                LintPlugins::REACT
                    | LintPlugins::TYPESCRIPT
                    | LintPlugins::UNICORN
                    | LintPlugins::OXC
                    | LintPlugins::JSX_A11Y,
            ),
            globals: None,
            rules: ResolvedOxlintOverrideRules { builtin_rules: vec![], external_rules: vec![] },
        }]);
        let store = ConfigStore::new(
            Config::new(
                base_rules,
                vec![],
                OxlintCategories::default(),
                LintConfig::default(),
                overrides,
            ),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );

        let rules_for_source_file = store.resolve("App.tsx".as_ref());
        let rules_for_test_file = store.resolve("App.test.tsx".as_ref());

        assert_eq!(rules_for_source_file.rules.len(), 1);
        assert_eq!(rules_for_test_file.rules.len(), 1);
        assert_eq!(rules_for_test_file.rules[0].0.id(), rules_for_source_file.rules[0].0.id());
    }

    #[test]
    fn test_remove_rule() {
        let base_rules = vec![no_explicit_any()];
        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            env: None,
            files: GlobSet::new(vec!["*.test.{ts,tsx}"]),
            exclude_files: GlobSet::default(),
            plugins: None,
            globals: None,
            rules: ResolvedOxlintOverrideRules {
                builtin_rules: vec![(
                    RuleEnum::TypescriptNoExplicitAny(TypescriptNoExplicitAny::default()),
                    RuleConfig::new(AllowWarnDeny::Allow),
                )],
                external_rules: vec![],
            },
        }]);

        let store = ConfigStore::new(
            Config::new(
                base_rules,
                vec![],
                OxlintCategories::default(),
                LintConfig::default(),
                overrides,
            ),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );
        assert_eq!(store.number_of_rules(false), Some(1));

        let rules_for_source_file = store.resolve("App.tsx".as_ref());
        assert_eq!(rules_for_source_file.rules.len(), 1);

        assert!(store.resolve("App.test.tsx".as_ref()).rules.is_empty());
        assert!(store.resolve("App.test.ts".as_ref()).rules.is_empty());
    }

    #[test]
    fn test_add_rule() {
        let base_rules = vec![no_explicit_any()];
        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            env: None,
            files: GlobSet::new(vec!["src/**/*.{ts,tsx}"]),
            exclude_files: GlobSet::default(),
            plugins: None,
            globals: None,
            rules: ResolvedOxlintOverrideRules {
                builtin_rules: vec![(
                    RuleEnum::EslintNoUnusedVars(EslintNoUnusedVars::default()),
                    RuleConfig::new(AllowWarnDeny::Warn),
                )],
                external_rules: vec![],
            },
        }]);

        let store = ConfigStore::new(
            Config::new(
                base_rules,
                vec![],
                OxlintCategories::default(),
                LintConfig::default(),
                overrides,
            ),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );
        assert_eq!(store.number_of_rules(false), Some(2));

        assert_eq!(store.resolve("App.tsx".as_ref()).rules.len(), 1);
        assert_eq!(store.resolve("src/App.tsx".as_ref()).rules.len(), 2);
        assert_eq!(store.resolve("src/App.ts".as_ref()).rules.len(), 2);
        assert_eq!(store.resolve("src/foo/bar/baz/App.tsx".as_ref()).rules.len(), 2);
        assert_eq!(store.resolve("src/foo/bar/baz/App.spec.tsx".as_ref()).rules.len(), 2);
    }

    #[test]
    fn test_number_of_rules_override_only() {
        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            env: None,
            files: GlobSet::new(vec!["src/**/*.{ts,tsx}"]),
            plugins: None,
            globals: None,
            rules: ResolvedOxlintOverrideRules {
                builtin_rules: vec![
                    (
                        RuleEnum::TypescriptNoExplicitAny(TypescriptNoExplicitAny::default()),
                        RuleConfig::new(AllowWarnDeny::Warn),
                    ),
                    (
                        RuleEnum::EslintNoUnusedVars(EslintNoUnusedVars::default()),
                        RuleConfig::new(AllowWarnDeny::Warn),
                    ),
                ],
                external_rules: vec![],
            },
            exclude_files: GlobSet::default(),
        }]);

        let store = ConfigStore::new(
            Config::new(
                vec![(
                    RuleEnum::EslintAccessorPairs(EslintAccessorPairs::default()),
                    RuleConfig::new(AllowWarnDeny::Warn),
                )],
                vec![],
                OxlintCategories::default(),
                LintConfig::default(),
                overrides,
            ),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );

        assert_eq!(store.number_of_rules(false), Some(3));
        assert_eq!(store.number_of_rules(true), Some(3));
    }

    #[test]
    fn test_number_of_rules_dedupes_same_rule_across_overrides() {
        let overrides = ResolvedOxlintOverrides::new(vec![
            ResolvedOxlintOverride {
                external_plugins: None,
                env: None,
                files: GlobSet::new(vec!["*.ts"]),
                plugins: None,
                globals: None,
                rules: ResolvedOxlintOverrideRules {
                    builtin_rules: vec![
                        (
                            RuleEnum::EslintCurly(EslintCurly::default()),
                            RuleConfig::new(AllowWarnDeny::Warn),
                        ),
                        (
                            RuleEnum::EslintNoUnusedVars(EslintNoUnusedVars::default()),
                            RuleConfig::new(AllowWarnDeny::Warn),
                        ),
                    ],
                    external_rules: vec![],
                },
                exclude_files: GlobSet::default(),
            },
            ResolvedOxlintOverride {
                external_plugins: None,
                env: None,
                files: GlobSet::new(vec!["*.tsx"]),
                plugins: None,
                globals: None,
                rules: ResolvedOxlintOverrideRules {
                    builtin_rules: vec![(
                        RuleEnum::EslintNoUnusedVars(EslintNoUnusedVars::default()),
                        RuleConfig::new(AllowWarnDeny::Deny),
                    )],
                    external_rules: vec![],
                },
                exclude_files: GlobSet::default(),
            },
        ]);

        let store = ConfigStore::new(
            Config::new(
                vec![],
                vec![],
                OxlintCategories::default(),
                LintConfig::default(),
                overrides,
            ),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );

        assert_eq!(store.number_of_rules(false), Some(2));
    }

    #[test]
    fn test_number_of_rules_dedupes_root_and_override_same_rule() {
        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            env: None,
            files: GlobSet::new(vec!["*.ts"]),
            plugins: None,
            globals: None,
            rules: ResolvedOxlintOverrideRules {
                builtin_rules: vec![(
                    RuleEnum::TypescriptNoExplicitAny(TypescriptNoExplicitAny::default()),
                    RuleConfig::new(AllowWarnDeny::Deny),
                )],
                external_rules: vec![],
            },
            exclude_files: GlobSet::default(),
        }]);

        let store = ConfigStore::new(
            Config::new(
                vec![no_explicit_any()],
                vec![],
                OxlintCategories::default(),
                LintConfig::default(),
                overrides,
            ),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );

        assert_eq!(store.number_of_rules(false), Some(1));
        assert_eq!(store.number_of_rules(true), Some(1));
    }

    #[test]
    fn test_change_rule_severity() {
        let base_rules = vec![no_explicit_any()];
        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            env: None,
            files: GlobSet::new(vec!["src/**/*.{ts,tsx}"]),
            exclude_files: GlobSet::default(),
            plugins: None,
            globals: None,
            rules: ResolvedOxlintOverrideRules {
                builtin_rules: vec![(
                    RuleEnum::TypescriptNoExplicitAny(TypescriptNoExplicitAny::default()),
                    RuleConfig::new(AllowWarnDeny::Deny),
                )],
                external_rules: vec![],
            },
        }]);

        let store = ConfigStore::new(
            Config::new(
                base_rules,
                vec![],
                OxlintCategories::default(),
                LintConfig::default(),
                overrides,
            ),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );
        assert_eq!(store.number_of_rules(false), Some(1));

        let app = store.resolve("App.tsx".as_ref()).rules;
        assert_eq!(app.len(), 1);
        assert_eq!(app[0].1.severity, AllowWarnDeny::Warn);

        let src_app = store.resolve("src/App.tsx".as_ref()).rules;
        assert_eq!(src_app.len(), 1);
        assert_eq!(src_app[0].1.severity, AllowWarnDeny::Deny);
    }

    #[test]
    fn test_add_plugins() {
        let base_config = LintConfig { plugins: LintPlugins::IMPORT, ..Default::default() };
        let overrides = ResolvedOxlintOverrides::new(vec![
            ResolvedOxlintOverride {
                external_plugins: None,
                env: None,
                files: GlobSet::new(vec!["*.jsx", "*.tsx"]),
                exclude_files: GlobSet::default(),
                plugins: Some(LintPlugins::REACT),
                globals: None,
                rules: ResolvedOxlintOverrideRules {
                    builtin_rules: vec![],
                    external_rules: vec![],
                },
            },
            ResolvedOxlintOverride {
                external_plugins: None,
                env: None,
                files: GlobSet::new(vec!["*.ts", "*.tsx"]),
                exclude_files: GlobSet::default(),
                plugins: Some(LintPlugins::TYPESCRIPT),
                globals: None,
                rules: ResolvedOxlintOverrideRules {
                    builtin_rules: vec![],
                    external_rules: vec![],
                },
            },
        ]);

        let store = ConfigStore::new(
            Config::new(vec![], vec![], OxlintCategories::default(), base_config, overrides),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );

        assert_eq!(store.base.base.config.plugins, LintPlugins::IMPORT);

        let app = store.resolve("other.mjs".as_ref()).config;
        assert_eq!(app.plugins, LintPlugins::IMPORT);

        let app = store.resolve("App.jsx".as_ref()).config;
        assert_eq!(app.plugins, LintPlugins::IMPORT | LintPlugins::REACT);

        let app = store.resolve("App.ts".as_ref()).config;
        assert_eq!(app.plugins, LintPlugins::IMPORT | LintPlugins::TYPESCRIPT);

        let app = store.resolve("App.tsx".as_ref()).config;
        assert_eq!(app.plugins, LintPlugins::IMPORT | LintPlugins::REACT | LintPlugins::TYPESCRIPT);
    }

    #[test]
    fn test_add_env() {
        let base_config = LintConfig { plugins: LintPlugins::ESLINT, ..Default::default() };
        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            env: Some(OxlintEnv::from_iter(["es2024".to_string()])),
            files: GlobSet::new(vec!["*.tsx"]),
            exclude_files: GlobSet::default(),
            plugins: None,
            globals: None,
            rules: ResolvedOxlintOverrideRules { builtin_rules: vec![], external_rules: vec![] },
        }]);

        let store = ConfigStore::new(
            Config::new(vec![], vec![], OxlintCategories::default(), base_config, overrides),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );
        assert!(!store.base.base.config.env.contains("React"));

        let app = store.resolve("App.tsx".as_ref()).config;
        assert!(app.env.contains("es2024"));
    }

    #[test]
    fn test_replace_env() {
        let base_config =
            LintConfig { env: OxlintEnv::from_iter(["es2024".into()]), ..Default::default() };
        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            files: GlobSet::new(vec!["*.tsx"]),
            exclude_files: GlobSet::default(),
            env: Some(from_json!({ "es2024": false })),
            plugins: None,
            globals: None,
            rules: ResolvedOxlintOverrideRules { builtin_rules: vec![], external_rules: vec![] },
        }]);

        let store = ConfigStore::new(
            Config::new(vec![], vec![], OxlintCategories::default(), base_config, overrides),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );
        assert!(store.base.base.config.env.contains("es2024"));

        let app = store.resolve("App.tsx".as_ref()).config;
        assert!(!app.env.contains("es2024"));
    }

    #[test]
    fn test_add_globals() {
        let base_config = LintConfig { plugins: LintPlugins::ESLINT, ..Default::default() };

        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            files: GlobSet::new(vec!["*.tsx"]),
            exclude_files: GlobSet::default(),
            env: None,
            plugins: None,
            globals: Some(from_json!({ "React": "readonly", "Secret": "writable" })),
            rules: ResolvedOxlintOverrideRules { builtin_rules: vec![], external_rules: vec![] },
        }]);

        let store = ConfigStore::new(
            Config::new(vec![], vec![], OxlintCategories::default(), base_config, overrides),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );
        assert!(!store.base.base.config.globals.is_enabled("React"));
        assert!(!store.base.base.config.globals.is_enabled("Secret"));

        let app = store.resolve("App.tsx".as_ref()).config;
        assert!(app.globals.is_enabled("React"));
        assert!(app.globals.is_enabled("Secret"));
    }

    #[test]
    fn test_external_rules_preserved_with_overrides() {
        // reproduction for https://github.com/oxc-project/oxc/issues/14504
        // the bug occurred due to a simple omission and the fix was simple.
        // this test is just to communicate what was going wrong and to avoid a regression.
        // i noticed js plugins aren't considered stable yet, so feel free to edit or remove this test

        let mut external_plugin_store = ExternalPluginStore::default();
        external_plugin_store.register_plugin(
            "./plugin.js".into(),
            "custom".into(),
            0,
            vec!["no-debugger".into()],
        );

        let rule_id = external_plugin_store.lookup_rule_id("custom", "no-debugger").unwrap();

        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            files: GlobSet::new(vec!["*.ts"]),
            exclude_files: GlobSet::default(),
            env: None,
            plugins: None,
            globals: None,
            rules: ResolvedOxlintOverrideRules { builtin_rules: vec![], external_rules: vec![] },
        }]);

        let store = ConfigStore::new(
            Config::new(
                vec![],
                vec![(rule_id, ExternalOptionsId::NONE, AllowWarnDeny::Deny)],
                OxlintCategories::default(),
                LintConfig::default(),
                overrides,
            ),
            FxHashMap::default(),
            external_plugin_store,
        );

        // Bug: external rules were lost when overrides matched
        let resolved = store.resolve("foo.ts".as_ref());
        assert_eq!(resolved.external_rules.len(), 1);
        assert_eq!(resolved.external_rules[0].0, rule_id);
    }

    #[test]
    fn test_replace_globals() {
        let base_config = LintConfig {
            plugins: LintPlugins::ESLINT,
            globals: from_json!({
                "React": "readonly",
                "Secret": "writable"
            }),
            ..Default::default()
        };

        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            files: GlobSet::new(vec!["*.tsx"]),
            exclude_files: GlobSet::default(),
            env: None,
            plugins: None,
            globals: Some(from_json!({ "React": "off", "Secret": "off" })),
            rules: ResolvedOxlintOverrideRules { builtin_rules: vec![], external_rules: vec![] },
        }]);

        let store = ConfigStore::new(
            Config::new(vec![], vec![], OxlintCategories::default(), base_config, overrides),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );
        assert!(store.base.base.config.globals.is_enabled("React"));
        assert!(store.base.base.config.globals.is_enabled("Secret"));

        let app = store.resolve("App.tsx".as_ref()).config;
        assert!(!app.globals.is_enabled("React"));
        assert!(!app.globals.is_enabled("Secret"));
    }

    #[test]
    fn test_override_rule_not_reset_by_later_override_with_different_plugins() {
        // This test reproduces the issue from https://github.com/oxc-project/oxc/issues/12859
        // When multiple overrides apply to a file and they have different plugins,
        // the later override should not reset rules that were explicitly set in earlier overrides.

        // Root config with react, typescript, unicorn plugins and restriction category
        let base_config = LintConfig {
            plugins: LintPlugins::REACT | LintPlugins::TYPESCRIPT | LintPlugins::UNICORN,
            metadata: Arc::default(),
            external_plugins: None,
            env: OxlintEnv::default(),
            settings: OxlintSettings::default(),
            globals: OxlintGlobals::default(),
            path: None,
            options: OxlintOptions::default(),
        };

        // Set up categories to enable restriction rules
        let mut categories = OxlintCategories::default();
        categories.insert(RuleCategory::Restriction, AllowWarnDeny::Warn);

        // Create overrides similar to the user's config
        let overrides = ResolvedOxlintOverrides::new(vec![
            // First override: typescript plugin for *.{ts,tsx,mts}
            ResolvedOxlintOverride {
                external_plugins: None,
                env: None,
                files: GlobSet::new(vec!["*.{ts,tsx,mts}"]),
                exclude_files: GlobSet::default(),
                plugins: Some(LintPlugins::TYPESCRIPT),
                globals: None,
                rules: ResolvedOxlintOverrideRules {
                    builtin_rules: vec![],
                    external_rules: vec![],
                },
            },
            // Second override: react plugin for *.{ts,tsx} with jsx-filename-extension turned off
            ResolvedOxlintOverride {
                external_plugins: None,
                env: None,
                files: GlobSet::new(vec!["*.{ts,tsx}"]),
                exclude_files: GlobSet::default(),
                plugins: Some(LintPlugins::REACT),
                globals: None,
                rules: ResolvedOxlintOverrideRules {
                    builtin_rules: vec![(
                        RuleEnum::ReactJsxFilenameExtension(ReactJsxFilenameExtension::default()),
                        RuleConfig::new(AllowWarnDeny::Allow),
                    )],
                    external_rules: vec![],
                },
            },
            // Third override: unicorn plugin for *.{ts,tsx,mts}
            ResolvedOxlintOverride {
                external_plugins: None,
                env: None,
                files: GlobSet::new(vec!["*.{ts,tsx,mts}"]),
                exclude_files: GlobSet::default(),
                plugins: Some(LintPlugins::UNICORN),
                globals: None,
                rules: ResolvedOxlintOverrideRules {
                    builtin_rules: vec![],
                    external_rules: vec![],
                },
            },
        ]);

        // Create base rules - jsx-filename-extension should be enabled by restriction category
        let base_rules = vec![(
            RuleEnum::ReactJsxFilenameExtension(ReactJsxFilenameExtension::default()),
            RuleConfig::new(AllowWarnDeny::Warn),
        )];

        let store = ConfigStore::new(
            Config::new(base_rules, vec![], categories, base_config, overrides),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );

        // Resolve rules for a .tsx file
        let rules_for_tsx = store.resolve("App.tsx".as_ref());

        // The jsx-filename-extension rule should be disabled (Allow) because the second override
        // explicitly set it to Allow, and the third override should not reset it
        let jsx_filename_rule = rules_for_tsx
            .rules
            .iter()
            .find(|(rule, _)| matches!(rule, RuleEnum::ReactJsxFilenameExtension(_)));

        // This test should fail with the current implementation
        // The bug causes the rule to be re-enabled (Warn) instead of staying disabled (Allow)
        assert!(
            jsx_filename_rule.is_none(),
            "jsx-filename-extension should be disabled (not present in active rules)"
        );
    }

    #[test]
    fn test_categories_only_applied_to_new_plugins_not_in_root() {
        // Test that categories are only applied to plugins that weren't in the root config

        // Root config with only typescript plugin
        let base_config = LintConfig {
            plugins: (LintPlugins::TYPESCRIPT),
            metadata: Arc::default(),
            external_plugins: None,
            env: OxlintEnv::default(),
            settings: OxlintSettings::default(),
            globals: OxlintGlobals::default(),
            path: None,
            options: OxlintOptions::default(),
        };

        // Set up categories
        let mut categories = OxlintCategories::default();
        categories.insert(RuleCategory::Restriction, AllowWarnDeny::Warn);

        // Override adds react plugin (new plugin not in root)
        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            env: None,
            files: GlobSet::new(vec!["*.tsx"]),
            exclude_files: GlobSet::default(),
            plugins: Some(LintPlugins::REACT),
            globals: None,
            rules: ResolvedOxlintOverrideRules { builtin_rules: vec![], external_rules: vec![] },
        }]);

        let store = ConfigStore::new(
            Config::new(vec![], vec![], categories, base_config, overrides),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );

        // For .tsx files, react rules should be enabled by categories since react wasn't in root
        let rules_for_tsx = store.resolve("App.tsx".as_ref());

        // Check that react rules are present (categories were applied to the new plugin)
        let has_react_rules =
            rules_for_tsx.rules.iter().any(|(rule, _)| rule.plugin_name() == "react");

        assert!(has_react_rules, "React rules should be enabled by categories for new plugin");
    }

    #[test]
    fn test_rule_config_override_replaces_properly() {
        let base_rules = vec![(
            RuleEnum::EslintNoUnusedVars(EslintNoUnusedVars::default()),
            RuleConfig::new(AllowWarnDeny::Deny),
        )];
        let override_rule =
            EslintNoUnusedVars::from_configuration(Value::from_str(r#"["local"]"#).unwrap())
                .unwrap();
        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            env: None,
            files: GlobSet::new(vec!["*.tsx"]),
            exclude_files: GlobSet::default(),
            plugins: None,
            globals: None,
            rules: ResolvedOxlintOverrideRules {
                builtin_rules: vec![(
                    RuleEnum::EslintNoUnusedVars(override_rule),
                    RuleConfig::new(AllowWarnDeny::Deny),
                )],
                external_rules: vec![],
            },
        }]);

        let store = ConfigStore::new(
            Config::new(
                base_rules.clone(),
                vec![],
                OxlintCategories::default(),
                LintConfig::default(),
                overrides,
            ),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );

        assert_eq!(
            format!("{:?}", base_rules[0].0),
            format!(
                "{:?}",
                store
                    .resolve("app.ts".as_ref())
                    .rules
                    .iter()
                    .find(|(rule, _)| matches!(rule, RuleEnum::EslintNoUnusedVars(_)))
                    .unwrap()
                    .0
            )
        );
        assert_ne!(
            format!("{:?}", base_rules[0].0),
            format!(
                "{:?}",
                store
                    .resolve("app.tsx".as_ref())
                    .rules
                    .iter()
                    .find(|(rule, _)| matches!(rule, RuleEnum::EslintNoUnusedVars(_)))
                    .unwrap()
                    .0
            )
        );
    }

    #[test]
    fn test_categories_not_reapplied_to_root_plugins() {
        // Test that categories are NOT re-applied to plugins that were already in root

        // Root config with react plugin
        let base_config = LintConfig {
            plugins: (LintPlugins::REACT),
            metadata: Arc::default(),
            external_plugins: None,
            env: OxlintEnv::default(),
            settings: OxlintSettings::default(),
            globals: OxlintGlobals::default(),
            path: None,
            options: OxlintOptions::default(),
        };

        // Set up categories
        let mut categories = OxlintCategories::default();
        categories.insert(RuleCategory::Restriction, AllowWarnDeny::Warn);

        // Base rules with jsx-filename-extension disabled
        let base_rules = vec![(
            RuleEnum::ReactJsxFilenameExtension(ReactJsxFilenameExtension::default()),
            RuleConfig::new(AllowWarnDeny::Allow), // Disabled at root
        )];

        // Override adds typescript plugin
        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            env: None,
            files: GlobSet::new(vec!["*.tsx"]),
            exclude_files: GlobSet::default(),
            plugins: Some(LintPlugins::TYPESCRIPT),
            globals: None,
            rules: ResolvedOxlintOverrideRules { builtin_rules: vec![], external_rules: vec![] },
        }]);

        let store = ConfigStore::new(
            Config::new(base_rules, vec![], categories, base_config, overrides),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );

        // For .tsx files, jsx-filename-extension should remain disabled
        let rules_for_tsx = store.resolve("App.tsx".as_ref());

        let jsx_filename_rule = rules_for_tsx
            .rules
            .iter()
            .find(|(rule, _)| matches!(rule, RuleEnum::ReactJsxFilenameExtension(_)));

        assert!(
            jsx_filename_rule.is_none(),
            "jsx-filename-extension should remain disabled (not re-enabled by categories)"
        );
    }

    #[test]
    fn test_number_of_rules() {
        let base_config = LintConfig::default();

        let base_rules = vec![
            (RuleEnum::EslintCurly(EslintCurly::default()), RuleConfig::new(AllowWarnDeny::Deny)),
            (
                // This is a type-aware, tsgolint rule
                RuleEnum::TypescriptNoMisusedPromises(TypescriptNoMisusedPromises::default()),
                RuleConfig::new(AllowWarnDeny::Deny),
            ),
        ];

        let base = Config::new(
            base_rules.clone(),
            vec![],
            OxlintCategories::default(),
            base_config.clone(),
            ResolvedOxlintOverrides::new(vec![]),
        );

        let store =
            ConfigStore::new(base.clone(), FxHashMap::default(), ExternalPluginStore::default());

        let mut nested_configs = FxHashMap::default();
        // Then add another so we have more than just the base config here.
        nested_configs.insert(PathBuf::from("nested"), base);

        let store_with_nested_configs = ConfigStore::new(
            Config::new(
                base_rules,
                vec![],
                OxlintCategories::default(),
                base_config,
                ResolvedOxlintOverrides::new(vec![]),
            ),
            nested_configs,
            ExternalPluginStore::default(),
        );

        // Should return only 1 rule when type-aware is disabled, and 2 when it's enabled.
        assert_eq!(store.number_of_rules(false), Some(1));
        assert_eq!(store.number_of_rules(true), Some(2));
        // Should return None when there are nested configs.
        assert_eq!(store_with_nested_configs.number_of_rules(false), None);
        assert_eq!(store_with_nested_configs.number_of_rules(true), None);
    }

    #[test]
    fn test_number_of_rules_includes_external_rules() {
        let base_config = LintConfig::default();
        let base_rules = vec![(
            RuleEnum::EslintCurly(EslintCurly::default()),
            RuleConfig::new(AllowWarnDeny::Deny),
        )];
        let base = Config::new(
            base_rules,
            vec![(ExternalRuleId::from_usize(1), ExternalOptionsId::NONE, AllowWarnDeny::Warn)],
            OxlintCategories::default(),
            base_config,
            ResolvedOxlintOverrides::new(vec![]),
        );

        let store = ConfigStore::new(base, FxHashMap::default(), ExternalPluginStore::default());

        // builtin (1) + external (1) = 2
        assert_eq!(store.number_of_rules(false), Some(2));
        assert_eq!(store.number_of_rules(true), Some(2));
    }

    #[test]
    fn test_external_rule_options_override_precedence() {
        // Prepare external plugin store with a custom plugin and rule
        let mut store = ExternalPluginStore::new(true);
        store.register_plugin(
            PathBuf::from("path/to/custom"),
            "custom".to_string(),
            0,
            vec!["my-rule".to_string()],
        );

        // Base config has external rule with options A, severity warn
        let base_external_rule_id = store.lookup_rule_id("custom", "my-rule").unwrap();
        let base_options_id = store.add_options(
            ExternalRuleId::DUMMY,
            &SmallVec::from([serde_json::json!({ "opt": "A" })]),
        );

        let base = Config::new(
            vec![],
            vec![(base_external_rule_id, base_options_id, AllowWarnDeny::Warn)],
            OxlintCategories::default(),
            LintConfig::default(),
            ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
                external_plugins: None,
                files: GlobSet::new(vec!["*.js"]),
                exclude_files: GlobSet::default(),
                env: None,
                globals: None,
                plugins: None,
                // Override redefines the same rule with options B and severity error
                rules: ResolvedOxlintOverrideRules {
                    builtin_rules: vec![],
                    external_rules: vec![(
                        base_external_rule_id,
                        store.add_options(
                            ExternalRuleId::DUMMY,
                            &SmallVec::from([serde_json::json!({ "opt": "B" })]),
                        ),
                        AllowWarnDeny::Deny,
                    )],
                },
            }]),
        );

        let config_store = ConfigStore::new(base, FxHashMap::default(), store);
        let resolved = config_store.resolve(&PathBuf::from_str("/root/a.js").unwrap());

        // Should prefer override (options B, severity error)
        assert_eq!(resolved.external_rules.len(), 1);
        let (rule_id, options_id, severity) = resolved.external_rules[0];
        assert_eq!(rule_id, base_external_rule_id);
        assert_eq!(severity, AllowWarnDeny::Deny);
        // `options_id` should not equal the base options ID
        assert_ne!(options_id, base_options_id);
    }

    #[test]
    fn test_type_aware_enabled_from_root_config() {
        let base = Config::new(
            vec![],
            vec![],
            OxlintCategories::default(),
            LintConfig {
                options: OxlintOptions { type_aware: Some(true), ..OxlintOptions::default() },
                ..LintConfig::default()
            },
            ResolvedOxlintOverrides::new(vec![]),
        );
        let store = ConfigStore::new(base, FxHashMap::default(), ExternalPluginStore::default());
        assert!(store.type_aware_enabled());
    }

    #[test]
    fn test_type_aware_disabled_by_default() {
        let base = Config::new(
            vec![],
            vec![],
            OxlintCategories::default(),
            LintConfig::default(),
            ResolvedOxlintOverrides::new(vec![]),
        );
        let store = ConfigStore::new(base, FxHashMap::default(), ExternalPluginStore::default());
        assert!(!store.type_aware_enabled());
    }

    #[test]
    fn test_type_check_enabled_from_root_config() {
        let base = Config::new(
            vec![],
            vec![],
            OxlintCategories::default(),
            LintConfig {
                options: OxlintOptions { type_check: Some(true), ..OxlintOptions::default() },
                ..LintConfig::default()
            },
            ResolvedOxlintOverrides::new(vec![]),
        );
        let store = ConfigStore::new(base, FxHashMap::default(), ExternalPluginStore::default());
        assert!(store.type_check_enabled());
    }

    /// The root config first, even without a file, then the nested ones in path order.
    #[test]
    fn test_type_check_config_paths() {
        let make = |type_check: bool, path: Option<&str>| {
            Config::new(
                vec![],
                vec![],
                OxlintCategories::default(),
                LintConfig {
                    options: OxlintOptions {
                        type_check: Some(type_check),
                        ..OxlintOptions::default()
                    },
                    path: path.map(PathBuf::from),
                    ..LintConfig::default()
                },
                ResolvedOxlintOverrides::new(vec![]),
            )
        };
        let mut nested = FxHashMap::default();
        nested.insert(PathBuf::from("/root/b"), make(true, Some("/root/b/.oxlintrc.json")));
        nested.insert(PathBuf::from("/root/a"), make(true, Some("/root/a/.oxlintrc.json")));
        nested.insert(PathBuf::from("/root/c"), make(false, Some("/root/c/.oxlintrc.json")));
        let store = ConfigStore::new(make(true, None), nested, ExternalPluginStore::default());

        assert_eq!(
            store.type_check_config_paths(),
            [
                None,
                Some(Path::new("/root/a/.oxlintrc.json")),
                Some(Path::new("/root/b/.oxlintrc.json"))
            ]
        );
    }

    #[test]
    fn test_type_check_disabled_by_default() {
        let base = Config::new(
            vec![],
            vec![],
            OxlintCategories::default(),
            LintConfig::default(),
            ResolvedOxlintOverrides::new(vec![]),
        );
        let store = ConfigStore::new(base, FxHashMap::default(), ExternalPluginStore::default());
        assert!(!store.type_check_enabled());
    }

    #[test]
    fn test_deny_warnings_enabled_from_root_config() {
        let base = Config::new(
            vec![],
            vec![],
            OxlintCategories::default(),
            LintConfig {
                options: OxlintOptions { deny_warnings: Some(true), ..OxlintOptions::default() },
                ..LintConfig::default()
            },
            ResolvedOxlintOverrides::new(vec![]),
        );
        let store = ConfigStore::new(base, FxHashMap::default(), ExternalPluginStore::default());
        assert!(store.deny_warnings());
    }

    #[test]
    fn test_deny_warnings_disabled_by_default() {
        let base = Config::new(
            vec![],
            vec![],
            OxlintCategories::default(),
            LintConfig::default(),
            ResolvedOxlintOverrides::new(vec![]),
        );
        let store = ConfigStore::new(base, FxHashMap::default(), ExternalPluginStore::default());
        assert!(!store.deny_warnings());
    }

    #[test]
    fn test_report_unused_disable_directives_from_root_config() {
        let base = Config::new(
            vec![],
            vec![],
            OxlintCategories::default(),
            LintConfig {
                options: OxlintOptions {
                    report_unused_disable_directives: Some(AllowWarnDeny::Warn),
                    ..OxlintOptions::default()
                },
                ..LintConfig::default()
            },
            ResolvedOxlintOverrides::new(vec![]),
        );
        let store = ConfigStore::new(base, FxHashMap::default(), ExternalPluginStore::default());
        assert_eq!(
            report_unused_disable_directives_for(&store, Path::new("/any/file.ts")),
            Some(AllowWarnDeny::Warn)
        );
    }

    #[test]
    fn test_report_unused_disable_directives_none_by_default() {
        let base = Config::new(
            vec![],
            vec![],
            OxlintCategories::default(),
            LintConfig::default(),
            ResolvedOxlintOverrides::new(vec![]),
        );
        let store = ConfigStore::new(base, FxHashMap::default(), ExternalPluginStore::default());
        assert_eq!(report_unused_disable_directives_for(&store, Path::new("/any/file.ts")), None);
    }

    /// The severity for reporting unused disable directives in `path`.
    fn report_unused_disable_directives_for(
        store: &ConfigStore,
        path: &Path,
    ) -> Option<AllowWarnDeny> {
        store.get_related_config(path).base.config.options.report_unused_disable_directives
    }

    /// Whether `path` reports TypeScript diagnostics, through the config which governs it.
    fn type_check_for(store: &ConfigStore, path: &Path) -> bool {
        store.get_related_config(path).type_check().unwrap_or(false)
    }

    /// Whether type-aware linting applies to `path`, through the config which governs it.
    fn type_aware_for(store: &ConfigStore, path: &Path) -> bool {
        store.get_related_config(path).type_aware().unwrap_or(false)
    }

    /// Whether eslint-style disable directives are respected in `path`.
    fn respect_eslint_disable_directives_for(store: &ConfigStore, path: &Path) -> bool {
        store
            .get_related_config(path)
            .base
            .config
            .options
            .respect_eslint_disable_directives
            .unwrap_or(true)
    }

    /// Builds a store whose root config uses `root_options` and which has one nested config in
    /// `/root/packages/app` using `nested_options`.
    fn store_with_nested_options(
        root_options: OxlintOptions,
        nested_options: OxlintOptions,
    ) -> ConfigStore {
        let make = |options: OxlintOptions| {
            Config::new(
                vec![],
                vec![],
                OxlintCategories::default(),
                LintConfig { options, ..LintConfig::default() },
                ResolvedOxlintOverrides::new(vec![]),
            )
        };
        let mut nested = FxHashMap::default();
        nested.insert(PathBuf::from("/root/packages/app"), make(nested_options));
        ConfigStore::new(make(root_options), nested, ExternalPluginStore::default())
    }

    #[test]
    fn test_type_aware_enabled_by_nested_config_only() {
        let store = store_with_nested_options(
            OxlintOptions::default(),
            OxlintOptions { type_aware: Some(true), ..OxlintOptions::default() },
        );

        // `tsgolint` has to run, even though the root config does not enable type-aware linting.
        assert!(store.type_aware_enabled());
        assert!(type_aware_for(&store, Path::new("/root/packages/app/src/index.ts")));
        // Only the files the nested config governs are linted with type-aware rules.
        assert!(!type_aware_for(&store, Path::new("/root/packages/other/src/index.ts")));
        assert!(!type_aware_for(&store, Path::new("/root/index.ts")));
    }

    #[test]
    fn test_type_aware_not_inherited_from_root_config() {
        let store = store_with_nested_options(
            OxlintOptions { type_aware: Some(true), ..OxlintOptions::default() },
            OxlintOptions::default(),
        );

        assert!(store.type_aware_enabled());
        // The root value is *not* inherited: only the config which governs the file is consulted,
        // so that a file is linted the same way whichever directory was opened. Sharing the option
        // is what `extends` is for.
        assert!(!type_aware_for(&store, Path::new("/root/packages/app/src/index.ts")));
        assert!(type_aware_for(&store, Path::new("/root/index.ts")));
    }

    #[test]
    fn test_type_aware_disabled_by_nested_config() {
        let store = store_with_nested_options(
            OxlintOptions { type_aware: Some(true), ..OxlintOptions::default() },
            OxlintOptions { type_aware: Some(false), ..OxlintOptions::default() },
        );

        assert!(store.type_aware_enabled());
        assert!(!type_aware_for(&store, Path::new("/root/packages/app/src/index.ts")));
        assert!(type_aware_for(&store, Path::new("/root/index.ts")));
    }

    #[test]
    fn test_type_check_enabled_by_nested_config_only() {
        let store = store_with_nested_options(
            OxlintOptions::default(),
            OxlintOptions { type_check: Some(true), ..OxlintOptions::default() },
        );

        assert!(store.type_check_enabled());
        // Only the files the nested config governs report the diagnostics.
        assert!(type_check_for(&store, Path::new("/root/packages/app/src/index.ts")));
        assert!(!type_check_for(&store, Path::new("/root/packages/other/src/index.ts")));
        assert!(!type_check_for(&store, Path::new("/root/index.ts")));
    }

    #[test]
    fn test_type_check_not_inherited_from_root_config() {
        let store = store_with_nested_options(
            OxlintOptions { type_check: Some(true), ..OxlintOptions::default() },
            OxlintOptions::default(),
        );

        // Like `typeAware`, the root value is *not* inherited: only the config which governs the
        // file is consulted. Sharing the option is what `extends` is for.
        assert!(!type_check_for(&store, Path::new("/root/packages/app/src/index.ts")));
        assert!(type_check_for(&store, Path::new("/root/index.ts")));
    }

    #[test]
    fn test_type_check_disabled_by_nested_config() {
        let store = store_with_nested_options(
            OxlintOptions { type_check: Some(true), ..OxlintOptions::default() },
            OxlintOptions { type_check: Some(false), ..OxlintOptions::default() },
        );

        assert!(!type_check_for(&store, Path::new("/root/packages/app/src/index.ts")));
        assert!(type_check_for(&store, Path::new("/root/index.ts")));
    }

    #[test]
    fn test_report_unused_disable_directives_per_config() {
        let store = store_with_nested_options(
            OxlintOptions {
                report_unused_disable_directives: Some(AllowWarnDeny::Warn),
                ..OxlintOptions::default()
            },
            OxlintOptions {
                report_unused_disable_directives: Some(AllowWarnDeny::Deny),
                ..OxlintOptions::default()
            },
        );

        assert_eq!(
            report_unused_disable_directives_for(&store, Path::new("/root/packages/app/index.ts")),
            Some(AllowWarnDeny::Deny)
        );
        assert_eq!(
            report_unused_disable_directives_for(&store, Path::new("/root/index.ts")),
            Some(AllowWarnDeny::Warn)
        );
    }

    #[test]
    fn test_report_unused_disable_directives_not_inherited_from_root_config() {
        let store = store_with_nested_options(
            OxlintOptions {
                report_unused_disable_directives: Some(AllowWarnDeny::Warn),
                ..OxlintOptions::default()
            },
            OxlintOptions::default(),
        );

        assert_eq!(
            report_unused_disable_directives_for(&store, Path::new("/root/packages/app/index.ts")),
            None
        );
        assert_eq!(
            report_unused_disable_directives_for(&store, Path::new("/root/index.ts")),
            Some(AllowWarnDeny::Warn)
        );
    }

    #[test]
    fn test_respect_eslint_disable_directives_per_config() {
        let store = store_with_nested_options(
            OxlintOptions::default(),
            OxlintOptions {
                respect_eslint_disable_directives: Some(false),
                ..OxlintOptions::default()
            },
        );

        // Defaults to `true` when no config sets it.
        assert!(respect_eslint_disable_directives_for(&store, Path::new("/root/index.ts")));
        assert!(!respect_eslint_disable_directives_for(
            &store,
            Path::new("/root/packages/app/index.ts")
        ));
    }

    #[test]
    fn test_respect_eslint_disable_directives_not_inherited_from_root_config() {
        let store = store_with_nested_options(
            OxlintOptions {
                respect_eslint_disable_directives: Some(false),
                ..OxlintOptions::default()
            },
            OxlintOptions::default(),
        );

        assert!(!respect_eslint_disable_directives_for(&store, Path::new("/root/index.ts")));
        // Back to the default, rather than the root config's `false`.
        assert!(respect_eslint_disable_directives_for(
            &store,
            Path::new("/root/packages/app/index.ts")
        ));
    }

    #[test]
    fn test_max_warnings_from_root_config() {
        let base = Config::new(
            vec![],
            vec![],
            OxlintCategories::default(),
            LintConfig {
                options: OxlintOptions { max_warnings: Some(3), ..OxlintOptions::default() },
                ..LintConfig::default()
            },
            ResolvedOxlintOverrides::new(vec![]),
        );
        let store = ConfigStore::new(base, FxHashMap::default(), ExternalPluginStore::default());
        assert_eq!(store.max_warnings(), Some(3));
    }

    #[test]
    fn test_max_warnings_disabled_by_default() {
        let base = Config::new(
            vec![],
            vec![],
            OxlintCategories::default(),
            LintConfig::default(),
            ResolvedOxlintOverrides::new(vec![]),
        );
        let store = ConfigStore::new(base, FxHashMap::default(), ExternalPluginStore::default());
        assert_eq!(store.max_warnings(), None);
    }

    fn config_from_str_with_defaults(s: &str) -> Config {
        let mut external_plugin_store = ExternalPluginStore::default();
        ConfigStoreBuilder::from_oxlintrc(
            false,
            serde_json::from_str::<Oxlintrc>(s).unwrap(),
            None,
            &mut external_plugin_store,
            None,
        )
        .unwrap()
        .build(&mut external_plugin_store)
        .unwrap()
    }

    #[test]
    fn test_print_config_uses_built_config() {
        let mut oxlintrc: Oxlintrc = serde_json::from_value(json!({
            "$schema": "test-schema",
            "plugins": ["unicorn"],
            "ignorePatterns": ["dist"],
            "env": { "browser": true },
            "globals": { "configuredGlobal": "readonly" },
            "rules": { "unicorn/no-null": "error", "no-console": "off" }
        }))
        .unwrap();
        oxlintrc.extends_configs.push(
            serde_json::from_value(json!({
                "options": { "maxWarnings": 3 },
                "overrides": [{
                    "files": ["*.ts"],
                    "excludeFiles": ["*.generated.ts"],
                    "plugins": ["typescript"],
                    "jsPlugins": [{ "name": "custom", "specifier": "eslint-plugin-custom" }],
                    "rules": { "@typescript-eslint/no-unused-vars": ["warn", { "args": "none" }] }
                }]
            }))
            .unwrap(),
        );
        let mut store = ExternalPluginStore::new(false);
        let config = ConfigStoreBuilder::from_oxlintrc(true, oxlintrc, None, &mut store, None)
            .unwrap()
            .with_builtin_plugins(LintPlugins::empty())
            .build(&mut store)
            .unwrap();
        let printed: Value = serde_json::from_str(&config.to_config_file(&store)).unwrap();

        assert_eq!(printed["$schema"], "test-schema");
        assert_eq!(printed["ignorePatterns"], json!(["dist"]));
        assert_eq!(printed["plugins"], json!([]));
        assert_eq!(printed["rules"], json!({ "no-console": "allow" }));
        assert_eq!(printed["env"]["browser"], true);
        assert_eq!(printed["globals"]["configuredGlobal"], "readonly");
        assert_eq!(printed["options"]["maxWarnings"], 3);
        assert_eq!(
            printed["overrides"],
            json!([{
                "files": ["**/*.ts"],
                "excludeFiles": ["**/*.generated.ts"],
                "plugins": ["typescript"],
                "jsPlugins": [{ "name": "custom", "specifier": "eslint-plugin-custom" }],
                "env": null,
                "globals": null,
                "rules": { "no-unused-vars": ["warn", { "args": "none" }] }
            }])
        );
    }

    #[test]
    fn test_print_config_resolved_metadata() {
        let path = PathBuf::from("fixtures/extends_config/metadata.json");
        let base = Oxlintrc::from_file(&path).unwrap();
        let root: Oxlintrc = serde_json::from_value(json!({
            "categories": { "pedantic": "error" },
            "ignorePatterns": ["dist"]
        }))
        .unwrap();
        let configs = [
            Oxlintrc { extends: vec![path], ..root.clone() },
            Oxlintrc { extends_configs: vec![base.clone()], ..root.clone() },
            Oxlintrc {
                extends_configs: vec![Oxlintrc {
                    extends_configs: vec![base],
                    ..Oxlintrc::default()
                }],
                ..root
            },
        ];

        for oxlintrc in configs {
            for schema in [None, Some("root-schema".to_string())] {
                let mut store = ExternalPluginStore::default();
                let config = ConfigStoreBuilder::from_oxlintrc(
                    false,
                    Oxlintrc { schema: schema.clone(), ..oxlintrc.clone() },
                    None,
                    &mut store,
                    None,
                )
                .unwrap()
                .build(&mut store)
                .unwrap();
                let printed: Oxlintrc =
                    serde_json::from_str(&config.to_config_file(&store)).unwrap();
                assert_eq!(
                    printed.schema.as_deref(),
                    Some(schema.as_deref().unwrap_or("inherited-schema"))
                );
                assert_eq!(printed.ignore_patterns, ["dist"]);
                assert_eq!(printed.extends, Vec::<PathBuf>::new());
                assert_eq!(
                    serde_json::to_value(printed.categories).unwrap(),
                    json!({ "correctness": "warn", "pedantic": "deny", "restriction": "allow" })
                );
            }
        }
    }

    #[test]
    fn test_print_config_inherited_js_plugins() {
        let path = PathBuf::from("fixtures/extends_config/js_plugins.json");
        let base = Oxlintrc::from_file(&path).unwrap();
        let root: Oxlintrc = serde_json::from_value(json!({
            "jsPlugins": ["eslint-plugin-root"],
            "overrides": [{
                "files": ["*.ts"],
                "jsPlugins": ["eslint-plugin-override"]
            }]
        }))
        .unwrap();
        let configs = [
            Oxlintrc { extends: vec![path], ..root.clone() },
            Oxlintrc { extends_configs: vec![base.clone()], ..root.clone() },
            Oxlintrc {
                extends_configs: vec![Oxlintrc { extends_configs: vec![base], ..root }],
                ..Oxlintrc::default()
            },
        ];
        let expected: Oxlintrc = serde_json::from_value(json!({
            "jsPlugins": [
                "eslint-plugin-root",
                "eslint-plugin-inherited",
                { "name": "custom", "specifier": "eslint-plugin-shared" }
            ]
        }))
        .unwrap();

        for oxlintrc in configs {
            let mut store = ExternalPluginStore::new(false);
            let config = ConfigStoreBuilder::from_oxlintrc(true, oxlintrc, None, &mut store, None)
                .unwrap()
                .build(&mut store)
                .unwrap();
            let printed: Oxlintrc = serde_json::from_str(&config.to_config_file(&store)).unwrap();
            assert_eq!(printed.external_plugins, expected.external_plugins);
        }
    }

    #[test]
    fn test_print_config_external_rule_options() {
        let mut store = ExternalPluginStore::default();
        store.register_plugin(
            PathBuf::from("path/to/custom"),
            "custom".to_string(),
            0,
            vec!["my-rule".to_string(), "no-options".to_string()],
        );
        let oxlintrc: Oxlintrc = serde_json::from_value(json!({
            "rules": {
                "custom/my-rule": ["warn", { "base": true }],
                "custom/no-options": "error"
            },
            "overrides": [
                {
                    "files": ["*.ts"],
                    "rules": { "custom/my-rule": ["error", ["nested"], null, true, 3] }
                },
                {
                    "files": ["*.test.ts"],
                    "rules": { "custom/my-rule": "off" }
                }
            ]
        }))
        .unwrap();
        let config = ConfigStoreBuilder::from_oxlintrc(true, oxlintrc, None, &mut store, None)
            .unwrap()
            .build(&mut store)
            .unwrap();
        let printed: Value = serde_json::from_str(&config.to_config_file(&store)).unwrap();

        assert_eq!(
            printed["rules"],
            json!({
                "custom/my-rule": ["warn", { "base": true }],
                "custom/no-options": "deny"
            })
        );
        assert_eq!(
            printed["overrides"][0]["rules"],
            json!({
                "custom/my-rule": ["deny", ["nested"], null, true, 3]
            })
        );
        assert_eq!(printed["overrides"][1]["rules"], json!({ "custom/my-rule": "allow" }));
    }

    #[test]
    fn test_resolved_rule_options() {
        let root = config_from_str_with_defaults(
            r#"{
                "rules": { "no-console": ["error", { "allow": ["warn"] }] },
                "overrides": [
                    {
                        "files": ["**/*.ts"],
                        "excludeFiles": ["**/*.skip.ts"],
                        "rules": { "no-console": ["warn", { "allow": ["info"] }] }
                    },
                    {
                        "files": ["**/*.test.ts"],
                        "rules": { "no-console": ["error", { "allow": ["error"] }] }
                    },
                    {
                        "files": ["**/*.disabled.ts", "**/*.reenabled.ts"],
                        "rules": { "no-console": "off" }
                    },
                    {
                        "files": ["**/*.defaults.ts", "**/*.reenabled.ts"],
                        "rules": { "no-console": "warn" }
                    }
                ]
            }"#,
        );
        let nested = config_from_str_with_defaults(
            r#"{ "rules": { "no-console": ["error", { "allow": ["debug"] }] } }"#,
        );
        let store = ConfigStore::new(
            root,
            FxHashMap::from_iter([(PathBuf::from("nested"), nested)]),
            ExternalPluginStore::default(),
        );

        for (path, severity, options) in [
            ("file.js", AllowWarnDeny::Deny, Some(json!([{ "allow": ["warn"] }]))),
            ("file.ts", AllowWarnDeny::Warn, Some(json!([{ "allow": ["info"] }]))),
            ("file.skip.ts", AllowWarnDeny::Deny, Some(json!([{ "allow": ["warn"] }]))),
            ("file.test.ts", AllowWarnDeny::Deny, Some(json!([{ "allow": ["error"] }]))),
            ("file.defaults.ts", AllowWarnDeny::Warn, None),
            ("file.reenabled.ts", AllowWarnDeny::Warn, None),
            ("nested/file.ts", AllowWarnDeny::Deny, Some(json!([{ "allow": ["debug"] }]))),
        ] {
            let resolved = store.resolve(Path::new(path));
            let (_, config) =
                resolved.rules.iter().find(|(rule, _)| rule.name() == "no-console").unwrap();
            assert_eq!(config.severity, severity, "{path}");
            assert_eq!(config.options.as_deref().map(|options| json!(options)), options, "{path}");
        }

        let disabled = store.resolve(Path::new("file.disabled.ts"));
        assert!(!disabled.rules.iter().any(|(rule, _)| rule.name() == "no-console"));
    }

    #[test]
    fn test_override_exclude_files_exclude_only_that_override() {
        let config = config_from_str_with_defaults(
            r#"
            {
                "overrides": [
                    {
                        "files": ["**/*.js"],
                        "excludeFiles": ["**/*.generated.js"],
                        "rules": { "no-var": "error" }
                    },
                    {
                        "files": ["**/*.js"],
                        "rules": { "no-console": "error" }
                    }
                ]
            }
            "#,
        );

        let regular = config.apply_overrides(Path::new("src/app.js"));
        assert!(
            regular.rules.iter().any(|(rule, _)| rule.name() == "no-var"),
            "first override should apply to regular JS files"
        );
        assert!(
            regular.rules.iter().any(|(rule, _)| rule.name() == "no-console"),
            "second override should apply to regular JS files"
        );

        let generated = config.apply_overrides(Path::new("src/app.generated.js"));
        assert!(
            !generated.rules.iter().any(|(rule, _)| rule.name() == "no-var"),
            "excludeFiles should exclude only the override where it is declared"
        );
        assert!(
            generated.rules.iter().any(|(rule, _)| rule.name() == "no-console"),
            "excludeFiles should not globally ignore the file"
        );

        let other = config.apply_overrides(Path::new("src/other.generated.js"));
        assert!(Arc::ptr_eq(&generated.rules, &other.rules));
        let regular_again = config.apply_overrides(Path::new("src/other.js"));
        assert!(regular_again.rules.iter().any(|(rule, _)| rule.name() == "no-var"));
    }

    #[test]
    fn test_override_new_plugin_does_not_reapply_categories_to_eslint_rules() {
        // ESLINT = 0 (bitflag value 0) causes `unconfigured_plugins.contains(ESLINT)`
        // to always return true, incorrectly including eslint rules when applying
        // categories to newly added plugins.
        let base_config = LintConfig { plugins: LintPlugins::default(), ..LintConfig::default() };

        let mut categories = OxlintCategories::default();
        categories.insert(RuleCategory::Suspicious, AllowWarnDeny::Warn);

        let base_rules = vec![(
            RuleEnum::EslintNoUnusedVars(EslintNoUnusedVars::default()),
            RuleConfig::new(AllowWarnDeny::Warn),
        )];

        let overrides = ResolvedOxlintOverrides::new(vec![ResolvedOxlintOverride {
            external_plugins: None,
            env: None,
            files: GlobSet::new(vec!["**/*.ts"]),
            exclude_files: GlobSet::default(),
            plugins: Some(LintPlugins::IMPORT),
            globals: None,
            rules: ResolvedOxlintOverrideRules { builtin_rules: vec![], external_rules: vec![] },
        }]);

        let store = ConfigStore::new(
            Config::new(base_rules, vec![], categories, base_config, overrides),
            FxHashMap::default(),
            ExternalPluginStore::default(),
        );

        let without_override = store.resolve("test.js".as_ref());
        let with_override = store.resolve("test.ts".as_ref());

        let eslint_rules_without = without_override
            .rules
            .iter()
            .filter(|(rule, _)| rule.plugin_name() == "eslint")
            .count();
        let eslint_rules_with =
            with_override.rules.iter().filter(|(rule, _)| rule.plugin_name() == "eslint").count();

        assert_eq!(
            eslint_rules_without, eslint_rules_with,
            "adding import plugin should not change the number of eslint rules"
        );
    }

    #[test]
    fn test_override_import_plugin_respects_correctness_off() {
        // https://github.com/oxc-project/oxc/issues/21472
        // When correctness is off and an override adds the import plugin,
        // no-unused-vars should not be re-enabled.
        let config = config_from_str_with_defaults(
            r#"
            {
                "categories": {
                    "correctness": "off"
                },
                "rules": {},
                "overrides": [
                    {
                        "files": ["**/*.ts"],
                        "plugins": ["import"]
                    }
                ]
            }
            "#,
        );

        let resolved = config.apply_overrides("testfile.ts".as_ref());

        let no_unused_vars =
            resolved.rules.iter().find(|(rule, _)| rule.name() == "no-unused-vars");

        assert!(
            no_unused_vars.is_none(),
            "no-unused-vars should not be re-enabled when correctness is off"
        );
    }
}
