use std::{borrow::Cow, fmt, sync::Arc};

use cow_utils::CowUtils;
use itertools::Itertools;
use rustc_hash::FxHashMap;
use schemars::{
    JsonSchema,
    r#gen::SchemaGenerator,
    schema::{ArrayValidation, InstanceType, Schema, SchemaObject},
};

#[cfg(feature = "ruledocs")]
use schemars::schema::SingleOrVec;

use serde::{
    Deserialize, Serialize, Serializer,
    de::{self, Deserializer, Visitor},
    ser::{SerializeMap, SerializeSeq},
};
use smallvec::SmallVec;

use oxc_diagnostics::{Error, OxcDiagnostic};

#[cfg(feature = "ruledocs")]
use crate::utils::should_skip_config_schema;
use crate::{
    AllowWarnDeny, ExternalPluginStore, FixKind, LintPlugins,
    external_plugin_store::{ExternalOptionsId, ExternalRuleId, ExternalRuleLookupError},
    rules::{RULES, RuleEnum},
    utils::is_eslint_rule_adapted_to_typescript,
};

/// Errors that can occur when overriding rules
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverrideRulesError {
    /// Error looking up a builtin rule
    RuleNotFound {
        /// The plugin the rule belongs to
        plugin_name: String,
        /// The missing rule name
        rule_name: String,
    },
    /// Error looking up an external rule
    ExternalRuleLookup(ExternalRuleLookupError),
    /// Error parsing rule configuration
    RuleConfiguration {
        /// The fully qualified rule name (e.g., "jest/no-hooks")
        rule_name: String,
        /// The error message from parsing
        message: String,
    },
}

impl fmt::Display for OverrideRulesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OverrideRulesError::RuleNotFound { plugin_name, rule_name } => {
                write!(f, "Rule '{rule_name}' not found in plugin '{plugin_name}'")
            }
            OverrideRulesError::ExternalRuleLookup(e) => write!(f, "{e}"),
            OverrideRulesError::RuleConfiguration { rule_name, message } => {
                write!(f, "Invalid configuration for rule `{rule_name}`:\n  {message}")
            }
        }
    }
}

impl std::error::Error for OverrideRulesError {}

impl From<ExternalRuleLookupError> for OverrideRulesError {
    fn from(e: ExternalRuleLookupError) -> Self {
        OverrideRulesError::ExternalRuleLookup(e)
    }
}

pub(super) type RuleSet = FxHashMap<RuleEnum, RuleConfig>;

/// Keeps original JSON options with the compiled rule's severity for config printing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleConfig {
    pub severity: AllowWarnDeny,
    pub options: Option<Arc<[serde_json::Value]>>,
    pub fix: Option<RuleFixMode>,
}

impl RuleConfig {
    pub fn new(severity: AllowWarnDeny) -> Self {
        Self { severity, options: None, fix: None }
    }
}

/// How a rule's fixes and suggestions are classified.
///
/// - `"none"`: report the diagnostic, but emit no fix or suggestion.
/// - `"safe"`: drop the dangerous flag, so a dangerous fix is applied with `--fix`
///   and a dangerous suggestion with `--fix-suggestions`.
/// - `"dangerous"`: add the dangerous flag, so fixes and suggestions are applied only
///   with `--fix-dangerously`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum RuleFixMode {
    None,
    Safe,
    Dangerous,
}

impl RuleFixMode {
    /// Reclassifies a fix of `kind` emitted by a rule. Returns [`FixKind::None`] if the
    /// fix must be dropped.
    pub fn apply(self, kind: FixKind) -> FixKind {
        match self {
            Self::None => FixKind::None,
            Self::Safe => kind.difference(FixKind::Dangerous),
            Self::Dangerous if kind.is_some() => kind.union(FixKind::Dangerous),
            Self::Dangerous => kind,
        }
    }
}

// TS type is `Record<string, RuleConf>`
//   - type SeverityConf = 0 | 1 | 2 | "off" | "warn" | "error";
//   - type RuleConf = SeverityConf | [SeverityConf, ...any[]];
// <https://github.com/eslint/eslint/blob/ce838adc3b673e52a151f36da0eedf5876977514/lib/shared/types.js#L12>
// Note: when update document comment, also update `DummyRuleMap`'s description in this file.
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct OxlintRules {
    /// List of all configured rules
    pub(crate) rules: Vec<ESLintRule>,
}

impl OxlintRules {
    pub fn new(rules: Vec<ESLintRule>) -> Self {
        Self { rules }
    }

    pub(super) fn from_resolved(
        builtin_rules: &[(RuleEnum, RuleConfig)],
        external_rules: &[(ExternalRuleId, ExternalOptionsId, AllowWarnDeny)],
        external_plugin_store: &ExternalPluginStore,
    ) -> Self {
        let builtin_rules = builtin_rules.iter().map(|(rule, config)| ESLintRule {
            plugin_name: rule.plugin_name().to_string(),
            rule_name: rule.name().to_string(),
            severity: config.severity,
            config: config.options.as_deref().unwrap_or_default().iter().cloned().collect(),
            fix: config.fix,
        });
        let external_rules = external_rules.iter().map(|(rule_id, options_id, severity)| {
            let (plugin_name, rule_name) =
                external_plugin_store.resolve_plugin_rule_names(*rule_id);
            ESLintRule {
                plugin_name: plugin_name.to_string(),
                rule_name: rule_name.to_string(),
                severity: *severity,
                config: external_plugin_store
                    .resolve_rule_options(*options_id)
                    .iter()
                    .cloned()
                    .collect(),
                fix: None,
            }
        });
        let mut rules: Vec<_> = builtin_rules.chain(external_rules).collect();
        rules.sort_unstable_by(|a, b| {
            (&a.plugin_name, &a.rule_name).cmp(&(&b.plugin_name, &b.rule_name))
        });
        Self::new(rules)
    }

    /// Returns `true` if there are no rules.
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }
}

/// A fully qualified rule name.
///
/// e.g. `eslint/no-console` or `react/rule-of-hooks`.
/// Includes the plugin name, the rule name, and the configuration for the rule (if any).
/// This does not imply the rule is known to the linter as that, only that it is configured.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ESLintRule {
    /// Name of the plugin: `eslint`, `react`, etc.
    pub plugin_name: String,
    /// Name of the rule: `no-console`, `prefer-const`, etc.
    pub rule_name: String,
    /// Severity of the rule: `off`, `warn`, `error`, etc.
    pub severity: AllowWarnDeny,
    /// JSON configuration for the rule, if any.
    /// `SmallVec` with inline capacity 1, because most rules have only one options object.
    pub config: SmallVec<[serde_json::Value; 1]>,
    /// How the rule's fixes are classified, if set.
    pub fix: Option<RuleFixMode>,
}

impl OxlintRules {
    pub(crate) fn override_rules(
        &self,
        rules_for_override: &mut RuleSet,
        external_rules_for_override: &mut FxHashMap<
            ExternalRuleId,
            (ExternalOptionsId, AllowWarnDeny),
        >,
        all_rules: &[RuleEnum],
        external_plugin_store: &mut ExternalPluginStore,
    ) -> Result<(), Vec<OverrideRulesError>> {
        let mut rules_to_replace = vec![];
        let mut errors = vec![];

        let lookup = self.rules.iter().into_group_map_by(|r| r.rule_name.as_str());

        for (name, rule_configs) in &lookup {
            let rules_map = rules_for_override
                .iter()
                .filter(|&(r, _)| r.name() == *name)
                .map(|(r, _)| (r.plugin_name(), r))
                .collect::<FxHashMap<_, _>>();

            for rule_config in rule_configs {
                let (rule_name, plugin_name) = transform_rule_and_plugin_name(
                    &rule_config.rule_name,
                    &rule_config.plugin_name,
                );
                let severity = rule_config.severity;

                if LintPlugins::try_from(plugin_name).is_ok() {
                    let rule = rules_map.get(&plugin_name).copied().or_else(|| {
                        all_rules
                            .iter()
                            .find(|r| r.name() == rule_name && r.plugin_name() == plugin_name)
                    });
                    if let Some(rule) = rule {
                        // If the user provided a non-empty options array for a rule that does not
                        // declare a `config =` type in its declaration, treat this as an invalid
                        // configuration and report an error.
                        if !rule_config.config.is_empty() && !rule.has_config() {
                            errors.push(OverrideRulesError::RuleConfiguration {
                                rule_name: rule_config.full_name().into_owned(),
                                message: "This rule does not accept configuration options."
                                    .to_string(),
                            });
                            continue;
                        }

                        // Configs are stored as `SmallVec<[Value; 1]>`, but `from_configuration` expects
                        // a single `Value` with `Value::Null` being the equivalent of empty config
                        let config = if rule_config.config.is_empty() {
                            serde_json::Value::Null
                        } else {
                            serde_json::Value::Array(rule_config.config.to_vec())
                        };
                        match rule.from_configuration(config) {
                            Ok(configured_rule) => {
                                rules_to_replace.push((
                                    configured_rule,
                                    RuleConfig {
                                        severity,
                                        options: (!rule_config.config.is_empty())
                                            .then(|| Arc::from(rule_config.config.as_slice())),
                                        fix: rule_config.fix,
                                    },
                                ));
                            }
                            Err(e) => {
                                errors.push(OverrideRulesError::RuleConfiguration {
                                    rule_name: rule_config.full_name().into_owned(),
                                    message: e.to_string(),
                                });
                            }
                        }
                    } else if RULES
                        .iter()
                        .any(|rule| rule.name() == rule_name && rule.plugin_name() == plugin_name)
                    {
                        // Known builtin rule, but unavailable in this config because its plugin
                        // is disabled. Preserve the historical behavior of ignoring it rather than
                        // treating the config as invalid.
                    } else {
                        errors.push(OverrideRulesError::RuleNotFound {
                            plugin_name: plugin_name.to_string(),
                            rule_name: rule_name.to_string(),
                        });
                    }
                } else {
                    // Plugin name is not a built-in plugin. If external plugins are enabled,
                    // try to resolve it as an external JS plugin; otherwise ignore it.
                    if external_plugin_store.is_enabled() {
                        if rule_config.fix.is_some() {
                            errors.push(OverrideRulesError::RuleConfiguration {
                                rule_name: rule_config.full_name().into_owned(),
                                message: "`fix` is not supported for JS plugin rules yet."
                                    .to_string(),
                            });
                            continue;
                        }
                        match external_plugin_store.lookup_rule_id(plugin_name, rule_name) {
                            Ok(external_rule_id) => {
                                let options_id = external_plugin_store
                                    .add_options(external_rule_id, &rule_config.config);

                                external_rules_for_override
                                    .entry(external_rule_id)
                                    .and_modify(|(opts_id, sev)| {
                                        *opts_id = options_id;
                                        *sev = severity;
                                    })
                                    .or_insert((options_id, severity));
                            }
                            Err(e) => {
                                let error = OverrideRulesError::ExternalRuleLookup(e);
                                if !errors.contains(&error) {
                                    errors.push(error);
                                }
                            }
                        }
                    }
                }
            }
        }

        if !errors.is_empty() {
            // Sort by the error message so output is stable. The key is computed once per error
            // rather than once per comparison, which also keeps the `Display` impl out of the sort.
            errors.sort_by_cached_key(std::string::ToString::to_string);
            return Err(errors);
        }

        for (rule, config) in rules_to_replace {
            let _ = rules_for_override.remove(&rule);
            rules_for_override.insert(rule, config);
        }

        Ok(())
    }
}

fn transform_rule_and_plugin_name<'a>(
    rule_name: &'a str,
    plugin_name: &'a str,
) -> (&'a str, &'a str) {
    let plugin_name = match plugin_name {
        "typescript" if is_eslint_rule_adapted_to_typescript(rule_name) => "eslint",
        _ => plugin_name,
    };

    (rule_name, plugin_name)
}

impl JsonSchema for OxlintRules {
    fn schema_name() -> String {
        "OxlintRules".to_owned()
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Borrowed("OxlintRules")
    }

    fn json_schema(r#gen: &mut SchemaGenerator) -> Schema {
        #[expect(unused)]
        #[derive(Debug, Clone, JsonSchema)]
        #[serde(untagged)]
        enum DummyRule {
            Toggle(AllowWarnDeny),
            ToggleAndConfig(ToggleAndConfig),
            Object(RuleConfigObject),
        }

        /// Object form of a rule configuration.
        ///
        /// ```json
        /// { "severity": "error", "options": [{ "allow": ["warn"] }], "fix": "none" }
        /// ```
        #[expect(unused)]
        #[derive(Debug, Clone, JsonSchema)]
        #[serde(deny_unknown_fields)]
        struct RuleConfigObject {
            /// Severity of the rule.
            severity: AllowWarnDeny,
            /// Options passed to the rule, same as the elements after the severity in the
            /// array form.
            options: Option<Vec<serde_json::Value>>,
            /// How the rule's fixes and suggestions are classified. If omitted, the rule
            /// decides.
            fix: Option<RuleFixMode>,
        }

        /// Object form of a rule configuration, for a rule without options.
        ///
        /// ```json
        /// { "severity": "error", "fix": "none" }
        /// ```
        #[expect(unused)]
        #[derive(Debug, Clone, JsonSchema)]
        #[serde(deny_unknown_fields)]
        struct RuleNoConfigObject {
            /// Severity of the rule.
            severity: AllowWarnDeny,
            /// How the rule's fixes and suggestions are classified. If omitted, the rule
            /// decides.
            fix: Option<RuleFixMode>,
        }

        #[expect(unused)]
        #[derive(Debug, Clone, JsonSchema)]
        #[serde(untagged)]
        enum RuleNoConfig {
            Toggle(AllowWarnDeny),
            ToggleOnly(ToggleOnly),
            Object(RuleNoConfigObject),
        }

        #[derive(Debug, Clone)]
        struct ToggleAndConfig;

        impl JsonSchema for ToggleAndConfig {
            fn is_referenceable() -> bool {
                false
            }

            fn schema_name() -> String {
                "ToggleAndConfig".to_string()
            }

            fn schema_id() -> Cow<'static, str> {
                "ToggleAndConfig".into()
            }

            fn json_schema(r#gen: &mut SchemaGenerator) -> Schema {
                SchemaObject {
                    instance_type: Some(InstanceType::Array.into()),
                    array: Some(Box::new(ArrayValidation {
                        items: Some(vec![r#gen.subschema_for::<AllowWarnDeny>()].into()),
                        min_items: Some(1),
                        additional_items: Some(Box::new(Schema::Bool(true))),
                        ..Default::default()
                    })),
                    ..Default::default()
                }
                .into()
            }
        }

        #[derive(Debug, Clone)]
        struct ToggleOnly;

        impl JsonSchema for ToggleOnly {
            fn is_referenceable() -> bool {
                false
            }

            fn schema_name() -> String {
                "ToggleOnly".to_string()
            }

            fn schema_id() -> Cow<'static, str> {
                "ToggleOnly".into()
            }

            fn json_schema(r#gen: &mut SchemaGenerator) -> Schema {
                SchemaObject {
                    instance_type: Some(InstanceType::Array.into()),
                    array: Some(Box::new(ArrayValidation {
                        items: Some(vec![r#gen.subschema_for::<AllowWarnDeny>()].into()),
                        min_items: Some(1),
                        max_items: Some(1),
                        additional_items: Some(Box::new(Schema::Bool(false))),
                        ..Default::default()
                    })),
                    ..Default::default()
                }
                .into()
            }
        }

        #[expect(unused)]
        #[derive(Debug)]
        struct DummyRuleMap(pub FxHashMap<String, DummyRule>);

        impl JsonSchema for DummyRuleMap {
            fn schema_name() -> String {
                "DummyRuleMap".to_string()
            }

            fn schema_id() -> Cow<'static, str> {
                "DummyRuleMap".into()
            }

            fn json_schema(r#gen: &mut SchemaGenerator) -> Schema {
                #[cfg(feature = "ruledocs")]
                fn resolve_references_in_schema<'a>(
                    schema: &'a Schema,
                    r#gen: &'a SchemaGenerator,
                ) -> &'a Schema {
                    let Some(current) = r#gen.dereference(schema) else {
                        return schema;
                    };

                    let Schema::Object(obj) = current else {
                        return schema;
                    };

                    // We only need to dereference array schemas for rule config.
                    // Reuse the schema for other cases.
                    if obj.array.as_ref().is_none_or(|array| {
                        // We need to dereference array schemas with at least 2 entries. A single entry array schema is used for configs which accepts an array.
                        // 2 entries means that it is a tuple config, and `AllowWarnDeny` needs to be appended for each entry in the tuple.
                        array
                            .items
                            .as_ref()
                            .is_none_or(|items| !matches!(items, SingleOrVec::Vec(_)))
                            &&
                            // We need to dereference array schemas with additional items. These should be handled as spread elements inside the config.
                            // So rule configurations like `[AllowWarnDeny, ...Config]` can be supported.
                            array.additional_items.is_none()
                    }) {
                        return schema;
                    }

                    // TODO: the reference should be removed from the generator.
                    current
                }

                // we expect that rules config items does not extend 4,294,967,295 entries.
                #[expect(clippy::cast_possible_truncation)]
                #[cfg(feature = "ruledocs")]
                fn rule_config_schema(r: &RuleEnum, r#gen: &mut SchemaGenerator) -> Schema {
                    fn with_default_rule_schema(
                        config_schema: Schema,
                        r#gen: &mut SchemaGenerator,
                    ) -> Schema {
                        SchemaObject {
                            subschemas: Some(Box::new(schemars::schema::SubschemaValidation {
                                any_of: Some(vec![
                                    r#gen.subschema_for::<RuleNoConfig>(),
                                    config_schema,
                                    r#gen.subschema_for::<RuleConfigObject>(),
                                ]),
                                ..Default::default()
                            })),
                            ..Default::default()
                        }
                        .into()
                    }

                    fn append_allow_warn_deny_to_schema(
                        config_schema: Schema,
                        r#gen: &mut SchemaGenerator,
                    ) -> Schema {
                        let Schema::Object(mut obj) = config_schema.clone() else {
                            return SchemaObject {
                                instance_type: Some(InstanceType::Array.into()),
                                array: Some(Box::new(ArrayValidation {
                                    items: Some(SingleOrVec::Vec(vec![
                                        r#gen.subschema_for::<AllowWarnDeny>(),
                                        config_schema,
                                    ])),
                                    min_items: Some(2),
                                    max_items: Some(2),
                                    ..Default::default()
                                })),
                                ..Default::default()
                            }
                            .into();
                        };

                        debug_assert!(
                            (u8::from(obj.array.is_some())
                                + u8::from(obj.object.is_some())
                                + u8::from(obj.reference.is_some()))
                                <= 1,
                            "Expected rule schema to be either an object, an array, or a reference, but not multiple"
                        );

                        if let Some(ref mut array) = obj.array {
                            debug_assert!(
                                array.items.is_none() || array.additional_items.is_none(),
                                "Expected rule to not contain items and additionalItems at the same time"
                            );
                            if array.additional_items.is_some() {
                                array.items = Some(SingleOrVec::Vec(vec![
                                    r#gen.subschema_for::<AllowWarnDeny>(),
                                ]));
                                array.min_items = Some(1);
                                array.max_items = None;
                                return Schema::Object(obj);
                            }
                            // We only need to handle the cases where multiple items exists,
                            // because single item array schema is used for rules which accepts an array as config,
                            // and we just need to append `AllowWarnDeny` for that case.
                            let Some(SingleOrVec::Vec(configs)) = array.items.clone() else {
                                return SchemaObject {
                                    instance_type: Some(InstanceType::Array.into()),
                                    array: Some(Box::new(ArrayValidation {
                                        items: Some(SingleOrVec::Vec(vec![
                                            r#gen.subschema_for::<AllowWarnDeny>(),
                                            config_schema,
                                        ])),
                                        min_items: Some(2),
                                        max_items: Some(2),
                                        ..Default::default()
                                    })),
                                    ..Default::default()
                                }
                                .into();
                            };

                            let mut items = Vec::with_capacity(configs.len().saturating_add(1));
                            items.push(r#gen.subschema_for::<AllowWarnDeny>());
                            items.extend(configs);

                            let config_length = items.len() as u32;

                            return SchemaObject {
                                instance_type: Some(InstanceType::Array.into()),
                                array: Some(Box::new(ArrayValidation {
                                    items: Some(SingleOrVec::Vec(items)),
                                    min_items: Some(2),
                                    max_items: Some(config_length),
                                    ..Default::default()
                                })),
                                ..Default::default()
                            }
                            .into();
                        }

                        if let Some(subschemas) = &mut obj.subschemas
                            && let Some(any_of) = &subschemas.any_of
                        {
                            subschemas.any_of = Some(
                                any_of
                                    .iter()
                                    .map(|schema| {
                                        append_allow_warn_deny_to_schema(schema.clone(), r#gen)
                                    })
                                    .collect(),
                            );

                            return obj.into();
                        }

                        SchemaObject {
                            instance_type: Some(InstanceType::Array.into()),
                            array: Some(Box::new(ArrayValidation {
                                items: Some(SingleOrVec::Vec(vec![
                                    r#gen.subschema_for::<AllowWarnDeny>(),
                                    config_schema,
                                ])),
                                min_items: Some(2),
                                max_items: Some(2),
                                ..Default::default()
                            })),
                            ..Default::default()
                        }
                        .into()
                    }

                    let Some(schema) = r.schema(r#gen) else {
                        return r#gen.subschema_for::<RuleNoConfig>();
                    };
                    let schema = resolve_references_in_schema(&schema, r#gen).clone();
                    let schema = append_allow_warn_deny_to_schema(schema, r#gen);
                    with_default_rule_schema(schema, r#gen)
                }

                let dummy_schema = r#gen.subschema_for::<DummyRule>();

                let rules_enum = RULES.iter().map(|r| {
                    #[cfg(feature = "ruledocs")]
                    let schema = if should_skip_config_schema(r) {
                        r#gen.subschema_for::<DummyRule>()
                    } else {
                        rule_config_schema(r, r#gen)
                    };
                    #[cfg(not(feature = "ruledocs"))]
                    let schema = r#gen.subschema_for::<DummyRule>();
                    if r.plugin_name() == "eslint" {
                        (r.name().to_string(), schema)
                    } else {
                        (format!("{}/{}", r.plugin_name().cow_replace('_', "-"), r.name()), schema)
                    }
                });

                SchemaObject {
                    metadata: Some(Box::new(schemars::schema::Metadata {
                        description: Some(
                            "See [Oxlint Rules](https://oxc.rs/docs/guide/usage/linter/rules.html)"
                                .to_string(),
                        ),
                        ..Default::default()
                    })),
                    instance_type: Some(InstanceType::Object.into()),
                    object: Some(Box::new(schemars::schema::ObjectValidation {
                        additional_properties: Some(Box::new(dummy_schema)),
                        properties: rules_enum.collect(),
                        ..Default::default()
                    })),
                    ..Default::default()
                }
                .into()
            }
        }

        r#gen.subschema_for::<DummyRuleMap>()
    }
}

impl Serialize for OxlintRules {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut rules = s.serialize_map(Some(self.rules.len()))?;

        for rule in &self.rules {
            let key = rule.full_name();
            rules.serialize_entry(&key, &RuleValueSer(rule))?;
        }

        rules.end()
    }
}

struct RuleValueSer<'a>(&'a ESLintRule);

impl Serialize for RuleValueSer<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let rule = self.0;
        if let Some(fix) = rule.fix {
            let mut map = serializer.serialize_map(None)?;
            map.serialize_entry("severity", rule.severity.as_str())?;
            if !rule.config.is_empty() {
                map.serialize_entry("options", rule.config.as_slice())?;
            }
            map.serialize_entry("fix", &fix)?;
            return map.end();
        }
        if rule.config.is_empty() {
            // Serialize a rule with no options as a single severity string.
            return serializer.serialize_str(rule.severity.as_str());
        }

        // Otherwise: serialize an array with severity and options.
        let mut seq = serializer.serialize_seq(Some(1 + rule.config.len()))?;
        seq.serialize_element(rule.severity.as_str())?;
        for option in &rule.config {
            seq.serialize_element(option)?;
        }
        seq.end()
    }
}

// Manually implement Deserialize because the type is a bit complex...
// - Handle single value form and array form
// - SeverityConf into AllowWarnDeny
// - Align plugin names
impl<'de> Deserialize<'de> for OxlintRules {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OxlintRulesVisitor;

        impl<'de> Visitor<'de> for OxlintRulesVisitor {
            type Value = OxlintRules;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str(
                    "Record<string, SeverityConf | [SeverityConf, ...any[]] | { severity: SeverityConf, options?: any[], fix?: FixMode }>",
                )
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: de::MapAccess<'de>,
            {
                let mut rules = vec![];
                while let Some((key, value)) = map.next_entry::<String, serde_json::Value>()? {
                    let (plugin_name, rule_name) = parse_rule_key(&key);
                    let (severity, config, fix) =
                        parse_rule_value(value).map_err(de::Error::custom)?;
                    rules.push(ESLintRule { plugin_name, rule_name, severity, config, fix });
                }

                Ok(OxlintRules { rules })
            }
        }

        deserializer.deserialize_any(OxlintRulesVisitor)
    }
}

fn parse_rule_key(name: &str) -> (String, String) {
    // For scoped packages (starting with `@`), split at the last `/` to handle
    // packages like `@eslint-react/naming-convention` with rule `rule-name`.
    // For non-scoped packages, split at the first `/`.
    let parts = if name.starts_with('@') { name.rsplit_once('/') } else { name.split_once('/') };

    let Some((plugin_name, rule_name)) = parts else {
        return (
            RULES
                .iter()
                .find(|r| r.name() == name)
                // plugins under the `eslint` scope are the only rules that are supported
                // to exist in the config file under just the rule name (no plugin)
                .map_or("eslint", RuleEnum::plugin_name)
                .to_string(),
            name.to_string(),
        );
    };
    unalias_plugin_name(plugin_name, rule_name)
}

/// Normalize a rule name to the canonical name used by diagnostics.
///
/// This removes the plugin prefix from ESLint rules and resolves plugin aliases such as
/// `@typescript-eslint` to `typescript`.
pub fn normalize_rule_name(name: &str) -> String {
    let (plugin_name, rule_name) = parse_rule_key(name);
    let plugin_name = super::plugins::plugin_display_name(&plugin_name);
    if plugin_name == "eslint" { rule_name } else { format!("{plugin_name}/{rule_name}") }
}

pub(super) fn unalias_plugin_name(plugin_name: &str, rule_name: &str) -> (String, String) {
    let normalized = super::plugins::normalize_plugin_name(plugin_name);
    let plugin_name = match normalized.as_ref() {
        // e.g. "@next/google-font-display", "@next/next/google-font-display"
        "@next" | "@next/next" => "nextjs".to_string(),
        plugin_name => match LintPlugins::try_from(plugin_name) {
            Ok(LintPlugins::ESLINT) => "eslint".to_string(),
            Ok(plugin) => {
                let plugin_name: &str = plugin.into();
                plugin_name.cow_replace('-', "_").into_owned()
            }
            Err(()) => normalized.into_owned(),
        },
    };

    (plugin_name, rule_name.to_string())
}

/// Severity, options, and fix mode of a rule value.
type ParsedRuleValue = (AllowWarnDeny, SmallVec<[serde_json::Value; 1]>, Option<RuleFixMode>);

fn parse_rule_value(value: serde_json::Value) -> Result<ParsedRuleValue, Error> {
    match value {
        serde_json::Value::String(_) | serde_json::Value::Number(_) => {
            let severity = AllowWarnDeny::try_from(&value)?;
            Ok((severity, SmallVec::new(), None))
        }

        serde_json::Value::Array(mut v) => {
            let Some((severity, config)) = v.split_first_mut() else {
                return Err(failed_to_parse_rule_value(
                    &serde_json::Value::Array(v).to_string(),
                    "Type should be `[SeverityConf, ...any[]`",
                )
                .into());
            };

            let severity = AllowWarnDeny::try_from(&*severity)?;
            let config = match config {
                // e.g. ["warn"], [0]
                [] => SmallVec::new(),
                // e.g. ["error", { type: "whatever" }]
                // Separate branch for this common case which uses the faster `SmallVec::from_buf`,
                // and avoids shifting the first element off the vector.
                [config] => SmallVec::from_buf([config.take()]),
                // e.g. ["error", { type: "whatever" }, ["len", "also"]]
                _ => {
                    v.remove(0);
                    SmallVec::from_vec(v)
                }
            };

            Ok((severity, config, None))
        }

        serde_json::Value::Object(map) => parse_rule_object(&map),

        _ => Err(failed_to_parse_rule_value(
            &value.to_string(),
            "Type should be `SeverityConf | [SeverityConf, ...any[]] | { severity: SeverityConf, options?: any[], fix?: FixMode }`",
        )
        .into()),
    }
}

// e.g. { "severity": "error", "options": [{ "allow": ["warn"] }], "fix": "none" }
fn parse_rule_object(
    map: &serde_json::Map<String, serde_json::Value>,
) -> Result<ParsedRuleValue, Error> {
    let value_string = || serde_json::Value::Object(map.clone()).to_string();
    let mut severity = None;
    let mut config = SmallVec::new();
    let mut fix = None;
    for (key, value) in map {
        match key.as_str() {
            "severity" => severity = Some(AllowWarnDeny::try_from(value)?),
            "options" => {
                let serde_json::Value::Array(options) = value else {
                    return Err(failed_to_parse_rule_value(
                        &value_string(),
                        "`options` should be an array",
                    )
                    .into());
                };
                config = options.iter().cloned().collect();
            }
            "fix" => {
                fix = Some(RuleFixMode::deserialize(value).map_err(|_| {
                    failed_to_parse_rule_value(
                        &value_string(),
                        "`fix` should be `\"none\" | \"safe\" | \"dangerous\"`",
                    )
                })?);
            }
            _ => {
                return Err(failed_to_parse_rule_value(
                    &value_string(),
                    &format!("Unknown key `{key}`. Expected `severity`, `options` or `fix`"),
                )
                .into());
            }
        }
    }
    let Some(severity) = severity else {
        return Err(failed_to_parse_rule_value(&value_string(), "`severity` is required").into());
    };
    Ok((severity, config, fix))
}

fn failed_to_parse_rule_value(value: &str, err: &str) -> OxcDiagnostic {
    OxcDiagnostic::error(format!("Failed to rule value {value:?} with error {err:?}"))
}

impl ESLintRule {
    /// Returns `<plugin_name>/<rule_name>` for non-eslint rules. For eslint rules, returns
    /// `<rule_name>`.
    // This is effectively the inverse operation for `parse_rule_key`.
    pub fn full_name(&self) -> Cow<'_, str> {
        if self.plugin_name == "eslint" {
            Cow::Borrowed(self.rule_name.as_str())
        } else {
            Cow::Owned(format!("{}/{}", self.plugin_name, self.rule_name))
        }
    }
}

#[cfg(test)]
#[expect(clippy::default_trait_access)]
mod test {
    use std::path::PathBuf;

    use rustc_hash::FxHashMap;
    use serde::Deserialize;
    use serde_json::{Value, json};

    use crate::{
        AllowWarnDeny, ExternalPluginStore,
        external_plugin_store::ExternalOptionsId,
        rules::{RULES, RuleEnum},
    };

    use super::{OxlintRules, RuleConfig, RuleFixMode, RuleSet};

    #[test]
    fn test_serialize_rule_options_round_trip() {
        let rules: OxlintRules = serde_json::from_value(json!({
            "no-debugger": "off",
            "no-console": ["warn", { "allow": ["warn"] }],
            "eqeqeq": ["error", "always", { "null": "ignore" }],
            "custom/no-options": ["error"],
            "@scope/custom/options": ["warn", ["first", "second"], null, true, 42]
        }))
        .unwrap();
        let serialized = serde_json::to_value(&rules).unwrap();
        assert_eq!(
            serialized,
            json!({
                "no-debugger": "allow",
                "no-console": ["warn", { "allow": ["warn"] }],
                "eqeqeq": ["deny", "always", { "null": "ignore" }],
                "custom/no-options": "deny",
                "@scope/custom/options": ["warn", ["first", "second"], null, true, 42]
            })
        );
        assert_eq!(serde_json::from_value::<OxlintRules>(serialized).unwrap(), rules);
    }

    #[test]
    fn test_parse_rules() {
        let rules = OxlintRules::deserialize(&json!({
            "no-console": "off",
            "foo/no-unused-vars": [1],
            "dummy": ["error", "arg1", "args2"],
            "@next/next/noop": 2,
            "@next/something": "error",
            "@tanstack/query/exhaustive-deps": "warn",
            "@scope/whatever": "warn",
        }))
        .unwrap();
        let mut rules = rules.rules.iter();

        let r1 = rules.next().unwrap();
        assert_eq!(r1.rule_name, "no-console");
        assert_eq!(r1.plugin_name, "eslint");
        assert!(r1.severity.is_allow());
        assert!(r1.config.is_empty());

        let r2 = rules.next().unwrap();
        assert_eq!(r2.rule_name, "no-unused-vars");
        assert_eq!(r2.plugin_name, "foo");
        assert!(r2.severity.is_warn_deny());
        assert!(r2.config.is_empty());

        let r3 = rules.next().unwrap();
        assert_eq!(r3.rule_name, "dummy");
        assert_eq!(r3.plugin_name, "eslint");
        assert!(r3.severity.is_warn_deny());
        assert_eq!(r3.config.as_slice(), &[serde_json::json!("arg1"), serde_json::json!("args2")]);

        // `@next/next` is aliased to `nextjs`
        let r4 = rules.next().unwrap();
        assert_eq!(r4.rule_name, "noop");
        assert_eq!(r4.plugin_name, "nextjs");
        assert!(r4.severity.is_warn_deny());
        assert!(r4.config.is_empty());

        // `@next` is also aliased to `nextjs`
        let r5 = rules.next().unwrap();
        assert_eq!(r5.rule_name, "something");
        assert_eq!(r5.plugin_name, "nextjs");
        assert!(r5.severity.is_warn_deny());
        assert!(r5.config.is_empty());

        // Scoped package with nested name - split at last `/`
        let r6 = rules.next().unwrap();
        assert_eq!(r6.rule_name, "exhaustive-deps");
        assert_eq!(r6.plugin_name, "@tanstack/query");
        assert!(r6.severity.is_warn_deny());
        assert!(r6.config.is_empty());

        let r7 = rules.next().unwrap();
        assert_eq!(r7.rule_name, "whatever");
        assert_eq!(r7.plugin_name, "@scope");
        assert!(r7.severity.is_warn_deny());
        assert!(r7.config.is_empty());
    }

    #[test]
    fn test_parse_rules_default() {
        let rules = OxlintRules::default();
        assert!(rules.is_empty());
    }

    fn r#override(rules: &mut RuleSet, rules_rc: &Value) {
        let rules_config = OxlintRules::deserialize(rules_rc).unwrap();
        let mut external_rules_for_override = FxHashMap::default();
        let mut external_linter_store = ExternalPluginStore::default();
        rules_config
            .override_rules(
                rules,
                &mut external_rules_for_override,
                &RULES,
                &mut external_linter_store,
            )
            .unwrap();
    }

    #[test]
    fn test_override_empty() {
        let mut rules = RuleSet::default();
        let configs = [json!({ "no-console": "error" }), json!({ "eslint/no-console": "error" })];

        for config in configs {
            rules.clear();
            r#override(&mut rules, &config);

            assert_eq!(rules.len(), 1, "{config:?}");
            let (rule, config) = rules.iter().next().unwrap();
            assert_eq!(rule.name(), "no-console", "{config:?}");
            assert_eq!(config.severity, AllowWarnDeny::Deny, "{config:?}");
        }
    }

    #[test]
    fn test_override_allow() {
        let mut rules = RuleSet::default();
        rules.insert(
            RuleEnum::EslintNoConsole(Default::default()),
            RuleConfig::new(AllowWarnDeny::Deny),
        );
        r#override(&mut rules, &json!({ "eslint/no-console": "off" }));

        assert!(!rules.values().any(|config| config.severity.is_warn_deny()));
    }

    #[test]
    fn test_override_plugin_prefix_duplicates() {
        let configs = [
            json!({ "@typescript-eslint/no-unused-vars": "error" }),
            json!({ "no-unused-vars": "off", "typescript/no-unused-vars": "error" }),
            json!({ "no-unused-vars": "off", "@typescript-eslint/no-unused-vars": "error" }),
        ];

        for config in &configs {
            let mut rules = RuleSet::default();
            r#override(&mut rules, config);

            assert_eq!(rules.len(), 1, "{config:?}");
            let (rule, config) = rules.iter().next().unwrap();
            assert_eq!(rule.name(), "no-unused-vars", "{config:?}");
            assert_eq!(config.severity, AllowWarnDeny::Deny, "{config:?}");
        }

        for config in &configs {
            let mut rules = RuleSet::default();
            rules.insert(
                RuleEnum::EslintNoUnusedVars(Default::default()),
                RuleConfig::new(AllowWarnDeny::Warn),
            );
            r#override(&mut rules, config);

            assert_eq!(rules.len(), 1, "{config:?}");
            let (rule, config) = rules.iter().next().unwrap();
            assert_eq!(rule.name(), "no-unused-vars", "{config:?}");
            assert_eq!(config.severity, AllowWarnDeny::Deny, "{config:?}");
        }
    }

    #[test]
    fn test_override_ignores_known_rule_when_plugin_disabled() {
        let rules_config =
            OxlintRules::deserialize(&json!({ "@typescript-eslint/no-namespace": "warn" }))
                .unwrap();
        let mut rules = RuleSet::default();
        let mut external_rules_for_override = FxHashMap::default();
        let mut external_linter_store = ExternalPluginStore::default();
        let all_rules = RULES
            .iter()
            .filter(|rule| rule.plugin_name() != "typescript")
            .cloned()
            .collect::<Vec<_>>();

        let result = rules_config.override_rules(
            &mut rules,
            &mut external_rules_for_override,
            &all_rules,
            &mut external_linter_store,
        );

        assert!(result.is_ok());
        assert!(rules.is_empty());
    }

    #[test]
    fn test_override_ignores_known_aliased_rule_when_plugin_disabled() {
        let rules_config =
            OxlintRules::deserialize(&json!({ "vitest/no-disabled-tests": "error" })).unwrap();
        let mut rules = RuleSet::default();
        let mut external_rules_for_override = FxHashMap::default();
        let mut external_linter_store = ExternalPluginStore::default();
        let all_rules = RULES
            .iter()
            .filter(|rule| rule.plugin_name() != "jest" && rule.plugin_name() != "vitest")
            .cloned()
            .collect::<Vec<_>>();

        let result = rules_config.override_rules(
            &mut rules,
            &mut external_rules_for_override,
            &all_rules,
            &mut external_linter_store,
        );

        assert!(result.is_ok());
        assert!(rules.is_empty());
    }

    #[test]
    fn test_normalize_plugin_name_in_rules() {
        use super::super::plugins::normalize_plugin_name;

        // Test eslint-plugin- and oxlint-plugin- prefix stripping
        assert_eq!(normalize_plugin_name("eslint-plugin-foo"), "foo");
        assert_eq!(normalize_plugin_name("eslint-plugin-react"), "react");
        assert_eq!(normalize_plugin_name("eslint-plugin-import"), "import");
        assert_eq!(normalize_plugin_name("oxlint-plugin-foo"), "foo");
        assert_eq!(normalize_plugin_name("oxlint-plugin-react"), "react");
        assert_eq!(normalize_plugin_name("oxlint-plugin-import"), "import");

        // Test @scope/eslint-plugin and @scope/oxlint-plugin suffix stripping
        assert_eq!(normalize_plugin_name("@foo/eslint-plugin"), "@foo");
        assert_eq!(normalize_plugin_name("@bar/eslint-plugin"), "@bar");
        assert_eq!(normalize_plugin_name("@foo/oxlint-plugin"), "@foo");
        assert_eq!(normalize_plugin_name("@bar/oxlint-plugin"), "@bar");

        // Test @scope/eslint-plugin-name and @scope/oxlint-plugin-name normalization
        assert_eq!(normalize_plugin_name("@foo/eslint-plugin-bar"), "@foo/bar");
        assert_eq!(normalize_plugin_name("@typescript-eslint/eslint-plugin"), "@typescript-eslint");
        assert_eq!(normalize_plugin_name("@foo/oxlint-plugin-bar"), "@foo/bar");
        assert_eq!(normalize_plugin_name("@typescript-eslint/oxlint-plugin"), "@typescript-eslint");

        // Test no change for already normalized names
        assert_eq!(normalize_plugin_name("react"), "react");
        assert_eq!(normalize_plugin_name("unicorn"), "unicorn");
        assert_eq!(normalize_plugin_name("@typescript-eslint"), "@typescript-eslint");
        assert_eq!(normalize_plugin_name("jsx-a11y"), "jsx-a11y");
    }

    #[test]
    fn test_parse_rules_with_eslint_plugin_prefix() {
        // Test that plugin package prefixes are properly normalized in various formats
        let rules = OxlintRules::deserialize(&json!({
            "eslint-plugin-react/jsx-uses-vars": "error",
            "eslint-plugin-unicorn/no-null": "warn",
            "oxlint-plugin-import/no-cycle": "error",
        }))
        .unwrap();

        let mut rules_iter = rules.rules.iter();

        let r1 = rules_iter.next().unwrap();
        assert_eq!(r1.rule_name, "jsx-uses-vars");
        assert_eq!(r1.plugin_name, "react");
        assert!(r1.severity.is_warn_deny());

        let r2 = rules_iter.next().unwrap();
        assert_eq!(r2.rule_name, "no-null");
        assert_eq!(r2.plugin_name, "unicorn");
        assert!(r2.severity.is_warn_deny());

        let r3 = rules_iter.next().unwrap();
        assert_eq!(r3.rule_name, "no-cycle");
        assert_eq!(r3.plugin_name, "import");
        assert!(r3.severity.is_warn_deny());
    }

    #[test]
    fn test_normalize_rule_name() {
        assert_eq!(super::normalize_rule_name("eslint/curly"), "curly");
        assert_eq!(
            super::normalize_rule_name("@typescript-eslint/no-unused-vars"),
            "typescript/no-unused-vars"
        );
        assert_eq!(
            super::normalize_rule_name("eslint-plugin-react/jsx-uses-vars"),
            "react/jsx-uses-vars"
        );
        assert_eq!(super::normalize_rule_name("jsx-a11y/alt-text"), "jsx-a11y/alt-text");
        assert_eq!(
            super::normalize_rule_name("react-perf/jsx-no-new-object-as-prop"),
            "react-perf/jsx-no-new-object-as-prop"
        );
        assert_eq!(super::normalize_rule_name("@next/next/no-img-element"), "next/no-img-element");
    }

    #[test]
    fn test_external_rule_options_are_recorded() {
        // Register a fake external plugin and rule
        let mut store = ExternalPluginStore::new(true);
        store.register_plugin(
            PathBuf::from("path/to/custom-plugin"),
            "custom".to_string(),
            0,
            vec!["my-rule".to_string()],
        );

        // Configure rule with options array (non-empty) and ensure options id != 0
        let rules = OxlintRules::deserialize(&json!({
            "custom/my-rule": ["warn", {"foo": 1}]
        }))
        .unwrap();

        let mut builtin_rules = RuleSet::default();
        let mut external_rules = FxHashMap::default();
        rules.override_rules(&mut builtin_rules, &mut external_rules, &RULES, &mut store).unwrap();

        assert_eq!(builtin_rules.len(), 0);
        assert_eq!(external_rules.len(), 1);
        let (_rule_id, &(options_id, severity)) = external_rules.iter().next().unwrap();
        assert_ne!(
            options_id,
            ExternalOptionsId::NONE,
            "non-empty options should allocate a new id"
        );
        assert_eq!(severity, AllowWarnDeny::Warn);

        // Now configure with no options which should map to reserved index 0
        let rules_no_opts = OxlintRules::deserialize(&json!({
            "custom/my-rule": "error"
        }))
        .unwrap();
        let mut builtin_rules = RuleSet::default();
        let mut external_rules = FxHashMap::default();
        rules_no_opts
            .override_rules(&mut builtin_rules, &mut external_rules, &RULES, &mut store)
            .unwrap();
        let (_rule_id, &(options_id, severity)) = external_rules.iter().next().unwrap();
        assert_eq!(options_id, ExternalOptionsId::NONE, "no options should use reserved id 0");
        assert_eq!(severity, AllowWarnDeny::Deny);
    }

    #[test]
    fn test_override_rules_errors_single() {
        let rules_config = OxlintRules::deserialize(&json!({
            "jest/no-hooks": ["error", { "foo": "bar" }],
        }))
        .unwrap();

        let mut builtin_rules = RuleSet::default();
        let mut external_rules = FxHashMap::default();
        let mut store = ExternalPluginStore::default();

        match rules_config.override_rules(
            &mut builtin_rules,
            &mut external_rules,
            &RULES,
            &mut store,
        ) {
            Err(errors) => {
                assert!(errors.len() == 1, "expected one error, got {errors:#?}");
                assert!(matches!(
                    &errors[0],
                    super::OverrideRulesError::RuleConfiguration { rule_name, message }
                    if rule_name == "jest/no-hooks" && message.contains("unknown field")
                ));
            }
            Ok(()) => panic!("expected errors from invalid config"),
        }
    }

    #[test]
    fn test_override_rules_errors_multiple() {
        let rules_config = OxlintRules::deserialize(&json!({
            "jest/no-hooks": ["error", { "foo": "bar" }],
            "eslint/no-return-assign": ["error", "foobar"]
        }))
        .unwrap();

        let mut builtin_rules = RuleSet::default();
        let mut external_rules = FxHashMap::default();
        let mut store = ExternalPluginStore::default();

        match rules_config.override_rules(
            &mut builtin_rules,
            &mut external_rules,
            &RULES,
            &mut store,
        ) {
            Err(errors) => {
                assert!(errors.len() == 2, "expected two errors, got {errors:#?}");
                assert!(matches!(
                    &errors[0],
                    super::OverrideRulesError::RuleConfiguration { rule_name, message }
                    if rule_name == "jest/no-hooks" && message.contains("unknown field")
                ));
                assert!(matches!(
                    &errors[1],
                    super::OverrideRulesError::RuleConfiguration { rule_name, message }
                    if rule_name == "no-return-assign" && message.contains("unknown variant `foobar`")
                ));
            }
            Ok(()) => panic!("expected errors from invalid config"),
        }
    }

    #[test]
    fn test_override_rules_errors_for_rules_without_config() {
        let rules_config = OxlintRules::deserialize(&json!({
            "eslint/no-debugger": ["error", { "some": "option" }]
        }))
        .unwrap();

        let mut builtin_rules = RuleSet::default();
        let mut external_rules = FxHashMap::default();
        let mut store = ExternalPluginStore::default();

        match rules_config.override_rules(
            &mut builtin_rules,
            &mut external_rules,
            &RULES,
            &mut store,
        ) {
            Err(errors) => {
                assert!(errors.len() == 1, "expected one error, got {errors:#?}");
                assert!(matches!(
                    &errors[0],
                    super::OverrideRulesError::RuleConfiguration { rule_name, .. }
                    if rule_name == "eslint/no-debugger" || rule_name == "no-debugger"
                ));
            }
            Ok(()) => panic!("expected errors from invalid config"),
        }
    }

    #[test]
    fn test_override_rules_errors_sorted() {
        let rules_config = OxlintRules::deserialize(&json!({
            "jest/no-hooks": ["error", { "foo": "bar" }],
            "eslint/no-return-assign": ["error", "foobar"]
        }))
        .unwrap();

        let mut builtin_rules = RuleSet::default();
        let mut external_rules = FxHashMap::default();
        let mut store = ExternalPluginStore::default();

        match rules_config.override_rules(
            &mut builtin_rules,
            &mut external_rules,
            &RULES,
            &mut store,
        ) {
            Err(errors) => {
                let strs: Vec<String> =
                    errors.iter().map(std::string::ToString::to_string).collect();
                assert!(strs.windows(2).all(|w| w[0] <= w[1]), "errors not sorted: {strs:#?}");
            }
            Ok(()) => panic!("expected errors from invalid configs"),
        }
    }

    /// Test that rules with dummy `config = Value` declarations don't error
    /// when configuration options are passed to them. These rules have manual
    /// `from_configuration` implementations but need `config =` in their
    /// `declare_oxc_lint!` macro to pass the `has_config()` check.
    #[test]
    fn test_rules_with_dummy_config_accept_options() {
        let rules_config = OxlintRules::deserialize(&json!({
            "eslint/no-empty-function": ["error", { "allow": ["functions"] }],
            "eslint/no-restricted-imports": ["error", { "paths": ["lodash"] }],
            "eslint/no-warning-comments": ["error", { "terms": ["todo", "fixme"] }],
            "jest/valid-title": ["error", { "ignoreSpaces": true }],
            "react/forbid-dom-props": ["error", { "forbid": ["id"] }]
        }))
        .unwrap();

        let mut builtin_rules = RuleSet::default();
        let mut external_rules = FxHashMap::default();
        let mut store = ExternalPluginStore::default();

        // These rules should accept configuration without errors
        rules_config
            .override_rules(&mut builtin_rules, &mut external_rules, &RULES, &mut store)
            .expect("rules with dummy config should accept configuration options");

        // Verify the rules were actually added
        assert!(
            builtin_rules.iter().any(|(r, _)| r.name() == "no-empty-function"),
            "no-empty-function should be in the rule set"
        );
        assert!(
            builtin_rules.iter().any(|(r, _)| r.name() == "no-restricted-imports"),
            "no-restricted-imports should be in the rule set"
        );
        assert!(
            builtin_rules.iter().any(|(r, _)| r.name() == "no-warning-comments"),
            "no-warning-comments should be in the rule set"
        );
        assert!(
            builtin_rules.iter().any(|(r, _)| r.name() == "valid-title"),
            "valid-title should be in the rule set"
        );
        assert!(
            builtin_rules.iter().any(|(r, _)| r.name() == "forbid-dom-props"),
            "forbid-dom-props should be in the rule set"
        );
    }

    #[test]
    fn test_parse_rule_object_form() {
        let rules = OxlintRules::deserialize(&json!({
            "no-console": { "severity": "warn", "options": [{ "allow": ["warn"] }], "fix": "none" },
            "no-debugger": { "severity": 2, "fix": "dangerous" },
            "no-eq-null": { "severity": "error", "fix": "safe" },
            "eqeqeq": { "severity": "off" },
        }))
        .unwrap();
        let rules: Vec<_> = rules
            .rules
            .iter()
            .map(|r| (r.rule_name.as_str(), r.severity, r.config.to_vec(), r.fix))
            .collect();
        assert_eq!(
            rules,
            [
                (
                    "no-console",
                    AllowWarnDeny::Warn,
                    vec![json!({ "allow": ["warn"] })],
                    Some(RuleFixMode::None)
                ),
                ("no-debugger", AllowWarnDeny::Deny, vec![], Some(RuleFixMode::Dangerous)),
                ("no-eq-null", AllowWarnDeny::Deny, vec![], Some(RuleFixMode::Safe)),
                ("eqeqeq", AllowWarnDeny::Allow, vec![], None),
            ]
        );
    }

    #[test]
    fn test_parse_rule_object_form_errors() {
        for (value, expected) in [
            (json!({ "fix": "none" }), "`severity` is required"),
            (json!({ "severity": "warn", "fix": "always" }), "`fix` should be"),
            (json!({ "severity": "warn", "options": {} }), "`options` should be an array"),
            (json!({ "severity": "warn", "autofix": false }), "Unknown key `autofix`"),
        ] {
            let err = OxlintRules::deserialize(&json!({ "no-console": value })).unwrap_err();
            assert!(err.to_string().contains(expected), "{value}: {err}");
        }
    }

    #[test]
    fn test_serialize_rule_object_form_round_trip() {
        let rules: OxlintRules = serde_json::from_value(json!({
            "no-console": { "severity": "warn", "options": [{ "allow": ["warn"] }], "fix": "none" },
            "no-debugger": { "severity": "error", "fix": "safe" },
            "eqeqeq": { "severity": "error", "options": ["always"] },
        }))
        .unwrap();
        let serialized = serde_json::to_value(&rules).unwrap();
        assert_eq!(
            serialized,
            json!({
                "no-console": { "severity": "warn", "options": [{ "allow": ["warn"] }], "fix": "none" },
                "no-debugger": { "severity": "deny", "fix": "safe" },
                "eqeqeq": ["deny", "always"],
            })
        );
        assert_eq!(serde_json::from_value::<OxlintRules>(serialized).unwrap(), rules);
    }

    #[test]
    fn test_override_rules_keeps_fix_mode() {
        let rules = OxlintRules::deserialize(&json!({
            "no-console": { "severity": "warn", "options": [{ "allow": ["warn"] }], "fix": "none" },
        }))
        .unwrap();
        let mut builtin_rules = RuleSet::default();
        let mut external_rules = FxHashMap::default();
        let mut store = ExternalPluginStore::default();
        rules.override_rules(&mut builtin_rules, &mut external_rules, &RULES, &mut store).unwrap();

        let (_, config) = builtin_rules.iter().find(|(r, _)| r.name() == "no-console").unwrap();
        assert_eq!(config.severity, AllowWarnDeny::Warn);
        assert_eq!(config.fix, Some(RuleFixMode::None));
        assert_eq!(config.options.as_deref(), Some(&[json!({ "allow": ["warn"] })][..]));
    }

    #[test]
    fn test_override_rules_rejects_fix_mode_for_external_rules() {
        let mut store = ExternalPluginStore::new(true);
        store.register_plugin(
            PathBuf::from("path/to/custom-plugin"),
            "custom".to_string(),
            0,
            vec!["my-rule".to_string()],
        );
        let rules = OxlintRules::deserialize(&json!({
            "custom/my-rule": { "severity": "warn", "fix": "none" }
        }))
        .unwrap();
        let mut builtin_rules = RuleSet::default();
        let mut external_rules = FxHashMap::default();
        let errors = rules
            .override_rules(&mut builtin_rules, &mut external_rules, &RULES, &mut store)
            .unwrap_err();
        assert!(matches!(
            &errors[..],
            [super::OverrideRulesError::RuleConfiguration { rule_name, message }]
            if rule_name == "custom/my-rule" && message.contains("JS plugin rules")
        ));
        assert!(external_rules.is_empty());
    }

    #[test]
    fn test_rule_fix_mode_apply() {
        use crate::FixKind;
        for (mode, kind, expected) in [
            (RuleFixMode::None, FixKind::SafeFix, FixKind::None),
            (RuleFixMode::None, FixKind::DangerousSuggestion, FixKind::None),
            (RuleFixMode::Safe, FixKind::DangerousFix, FixKind::SafeFix),
            (RuleFixMode::Safe, FixKind::DangerousSuggestion, FixKind::Suggestion),
            (RuleFixMode::Safe, FixKind::Suggestion, FixKind::Suggestion),
            (RuleFixMode::Dangerous, FixKind::SafeFix, FixKind::DangerousFix),
            (RuleFixMode::Dangerous, FixKind::Suggestion, FixKind::DangerousSuggestion),
            (RuleFixMode::Dangerous, FixKind::DangerousFix, FixKind::DangerousFix),
            (RuleFixMode::Dangerous, FixKind::None, FixKind::None),
        ] {
            assert_eq!(mode.apply(kind), expected, "{mode:?} {kind:?}");
        }
    }
}
