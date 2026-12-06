use std::borrow::Cow;

use rustc_hash::FxHashMap;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::utils::default_true;

// <https://github.com/gajus/eslint-plugin-jsdoc/blob/v50.5.0/docs/settings.md>
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema, PartialEq)]
pub struct JSDocPluginSettings {
    /// For all rules but NOT apply to `check-access` and `empty-tags` rule
    #[serde(default, rename = "ignorePrivate")]
    pub ignore_private: bool,

    /// For all rules but NOT apply to `empty-tags` rule
    #[serde(default, rename = "ignoreInternal")]
    pub ignore_internal: bool,

    /// Only for `require-(yields|returns|description|example|param|throws)` rule
    #[serde(default = "default_true", rename = "ignoreReplacesDocs")]
    pub ignore_replaces_docs: bool,

    /// Only for `require-(yields|returns|description|example|param|throws)` rule
    #[serde(default = "default_true", rename = "overrideReplacesDocs")]
    pub override_replaces_docs: bool,

    /// Only for `require-(yields|returns|description|example|param|throws)` rule
    #[serde(default, rename = "augmentsExtendsReplacesDocs")]
    pub augments_extends_replaces_docs: bool,

    /// Only for `require-(yields|returns|description|example|param|throws)` rule
    #[serde(default, rename = "implementsReplacesDocs")]
    pub implements_replaces_docs: bool,

    /// Only for `require-param-type` and `require-param-description` rule
    #[serde(default, rename = "exemptDestructuredRootsFromChecks")]
    pub exempt_destructured_roots_from_checks: bool,

    #[serde(default, rename = "tagNamePreference")]
    tag_name_preference: FxHashMap<String, TagNamePreference>,

    /// Tags whose name and type positions are checked, keyed by tag name.
    /// Each value may set `name` (`"text"`, `"name-defining"`, `"namepath-defining"`,
    /// `"namepath-referencing"`, `"namepath-or-url-referencing"` or `false`),
    /// `type` (`true`, `false` or a list of permitted types)
    /// and `required` (`"name"`, `"type"` and/or `"typeOrNameRequired"`).
    #[serde(default, rename = "structuredTags")]
    pub structured_tags: FxHashMap<String, StructuredTag>,
    // Not planning to support for now
    // min_lines: number
    // max_lines: number
    // mode: string("typescript" | "closure" | "jsdoc")
    //
    // TODO: Need more investigation to understand these usage...
    //
    // Only for `check-types` and `no-undefined-types` rule
    // preferred_types: Record<
    //   string,
    //   false | string | {
    //     message: string;
    //     replacement?: false | string;
    //     skipRootChecking?: boolean;
    //   }
    // >
    //
    // I know this but not sure how to implement
    // contexts: string[] | {
    //   disallowName?: string;
    //   allowName?: string;
    //   context?: string;
    //   comment?: string;
    //   tags?: string[];
    //   replacement?: string;
    //   minimum?: number;
    //   message?: string;
    //   forceRequireReturn?: boolean;
    // }[]
}

// `Default` attribute does not call custom `default = "path"` function!
impl Default for JSDocPluginSettings {
    fn default() -> Self {
        Self {
            ignore_private: false,
            ignore_internal: false,
            // Exists only for these defaults
            ignore_replaces_docs: true,
            override_replaces_docs: true,
            augments_extends_replaces_docs: false,
            implements_replaces_docs: false,
            exempt_destructured_roots_from_checks: false,
            tag_name_preference: FxHashMap::default(),
            structured_tags: FxHashMap::default(),
        }
    }
}

impl JSDocPluginSettings {
    /// Only for `check-tag-names` rule
    /// Return `Some(reason)` if blocked
    pub fn check_blocked_tag_name(&self, tag_name: &str) -> Option<Cow<'_, str>> {
        match self.tag_name_preference.get(tag_name) {
            Some(TagNamePreference::FalseOnly(_)) => {
                Some(Cow::Owned(format!("Unexpected tag `@{tag_name}`.")))
            }
            Some(TagNamePreference::ObjectWithMessage { message }) => Some(Cow::Borrowed(message)),
            _ => None,
        }
    }

    /// Only for `check-tag-names` rule
    /// Return `Some(reason)` if replacement found or default aliased
    pub fn check_preferred_tag_name(&self, original_name: &str) -> Option<Cow<'_, str>> {
        let reason = |preferred_name: &str| -> Cow<str> {
            Cow::Owned(format!("Replace tag `@{original_name}` with `@{preferred_name}`."))
        };

        match self.tag_name_preference.get(original_name) {
            Some(TagNamePreference::TagNameOnly(preferred_name)) => Some(reason(preferred_name)),
            Some(TagNamePreference::ObjectWithMessageAndReplacement { message, .. }) => {
                Some(Cow::Borrowed(message))
            }
            _ => {
                let aliased_name = default_preferred_tag_name(original_name);
                if aliased_name != original_name {
                    return Some(reason(aliased_name));
                }

                None
            }
        }
    }

    /// Resolve a configured preference or a default JSDoc alias (e.g. `return` to `returns`).
    pub fn preferred_tag_name<'s>(&'s self, name: &'s str) -> &'s str {
        if self.tag_name_preference.values().any(|pref| pref.replacement() == Some(name)) {
            return name;
        }
        self.tag_name_preference.get(name).map_or_else(
            || default_preferred_tag_name(name),
            |pref| pref.replacement().unwrap_or(name),
        )
    }

    /// Only for `check-tag-names` rule
    /// Return all user replacement tag names
    pub fn list_user_defined_tag_names(&self) -> Vec<&str> {
        self.tag_name_preference.values().filter_map(TagNamePreference::replacement).collect()
    }

    /// Validate `structuredTags` like `eslint-plugin-jsdoc` does before running any rule.
    /// Returns the error message for a tag that requires a position it also disallows.
    pub fn structured_tags_error(&self) -> Option<&'static str> {
        let mut tags = self.structured_tags.iter().collect::<Vec<_>>();
        tags.sort_unstable_by_key(|(name, _)| name.as_str());
        tags.into_iter().find_map(|(_, tag)| tag.validate())
    }

    /// Resolve original, known tag name to user preferred name
    /// If not defined, return original name
    pub fn resolve_tag_name<'s>(&'s self, original_name: &'s str) -> &'s str {
        self.tag_name_preference
            .get(original_name)
            .and_then(TagNamePreference::replacement)
            .unwrap_or(original_name)
    }
}

// https://github.com/gajus/eslint-plugin-jsdoc/blob/v50.5.0/docs/settings.md#default-preferred-aliases
fn default_preferred_tag_name(original_name: &str) -> &str {
    match original_name {
        "virtual" => "abstract",
        "extends" => "augments",
        "constructor" => "class",
        "const" => "constant",
        "defaultvalue" => "default",
        "desc" => "description",
        "host" => "external",
        "fileoverview" | "overview" => "file",
        "emits" => "fires",
        "func" | "method" => "function",
        "var" => "member",
        "arg" | "argument" => "param",
        "prop" => "property",
        "return" => "returns",
        "exception" => "throws",
        "yield" => "yields",
        _ => original_name,
    }
}

/// An entry of `settings.jsdoc.structuredTags`
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(default)]
pub struct StructuredTag {
    /// What the name position holds, or `false` to disallow it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<StructuredTagName>,
    /// `true` to allow a type, `false` to disallow it, or a list of permitted types.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub r#type: Option<StructuredTagType>,
    /// Positions that are required: `"name"`, `"type"` or `"typeOrNameRequired"`.
    pub required: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(untagged)]
pub enum StructuredTagName {
    Role(String),
    Allowed(bool),
}

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[serde(untagged)]
pub enum StructuredTagType {
    Allowed(bool),
    Types(Vec<String>),
}

impl StructuredTag {
    fn name_disallowed(&self) -> bool {
        matches!(self.name, Some(StructuredTagName::Allowed(false)))
    }

    fn type_disallowed(&self) -> bool {
        matches!(self.r#type, Some(StructuredTagType::Allowed(false)))
    }

    /// Port of the checks in `overrideTagStructure`
    fn validate(&self) -> Option<&'static str> {
        let requires = |position: &str| self.required.iter().any(|required| required == position);
        if requires("name") && self.name_disallowed() {
            return Some("Cannot add \"name\" to `require` with the tag's `name` set to `false`");
        }
        if requires("type") && self.type_disallowed() {
            return Some("Cannot add \"type\" to `require` with the tag's `type` set to `false`");
        }
        if requires("typeOrNameRequired") && self.name_disallowed() {
            return Some(
                "Cannot add \"typeOrNameRequired\" to `require` with the tag's `name` set to `false`",
            );
        }
        if requires("typeOrNameRequired") && self.type_disallowed() {
            return Some(
                "Cannot add \"typeOrNameRequired\" to `require` with the tag's `type` set to `false`",
            );
        }
        None
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema, PartialEq)]
#[serde(untagged)]
enum TagNamePreference {
    TagNameOnly(String),
    ObjectWithMessageAndReplacement { message: String, replacement: String },
    ObjectWithMessage { message: String },
    FalseOnly(bool), // Should care `true`...?
}

impl TagNamePreference {
    fn replacement(&self) -> Option<&str> {
        match self {
            Self::TagNameOnly(name)
            | Self::ObjectWithMessageAndReplacement { replacement: name, .. } => Some(name),
            _ => None,
        }
    }
}

#[cfg(test)]
mod test {
    use std::borrow::Cow;

    use serde::Deserialize;

    use super::JSDocPluginSettings;

    #[test]
    fn structured_tags_error() {
        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({
            "structuredTags": {
                "see": { "name": "namepath-referencing", "required": ["name"] },
                "throws": { "type": ["Error"], "required": ["typeOrNameRequired"] },
            }
        }))
        .unwrap();
        assert_eq!(settings.structured_tags_error(), None);

        for (tag, message) in [
            (
                serde_json::json!({ "name": false, "required": ["name"] }),
                "Cannot add \"name\" to `require` with the tag's `name` set to `false`",
            ),
            (
                serde_json::json!({ "type": false, "required": ["type"] }),
                "Cannot add \"type\" to `require` with the tag's `type` set to `false`",
            ),
            (
                serde_json::json!({ "name": false, "required": ["typeOrNameRequired"] }),
                "Cannot add \"typeOrNameRequired\" to `require` with the tag's `name` set to `false`",
            ),
            (
                serde_json::json!({ "type": false, "required": ["typeOrNameRequired"] }),
                "Cannot add \"typeOrNameRequired\" to `require` with the tag's `type` set to `false`",
            ),
        ] {
            let settings = JSDocPluginSettings::deserialize(
                &serde_json::json!({ "structuredTags": { "see": tag } }),
            )
            .unwrap();
            assert_eq!(settings.structured_tags_error(), Some(message));
        }
    }

    #[test]
    fn parse_defaults() {
        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({})).unwrap();

        assert!(!settings.ignore_private);
        assert!(!settings.ignore_internal);
        assert_eq!(settings.tag_name_preference.len(), 0);
        assert!(settings.ignore_replaces_docs);
        assert!(settings.override_replaces_docs);
        assert!(!settings.augments_extends_replaces_docs);
        assert!(!settings.implements_replaces_docs);

        let settings = JSDocPluginSettings::default();

        assert!(!settings.ignore_private);
        assert!(!settings.ignore_internal);
        assert_eq!(settings.tag_name_preference.len(), 0);
        assert!(settings.ignore_replaces_docs);
        assert!(settings.override_replaces_docs);
        assert!(!settings.augments_extends_replaces_docs);
        assert!(!settings.implements_replaces_docs);
    }

    #[test]
    fn parse_bools() {
        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({
            "ignorePrivate": true,
            "ignoreInternal": true,
        }))
        .unwrap();

        assert!(settings.ignore_private);
        assert!(settings.ignore_internal);
        assert_eq!(settings.tag_name_preference.len(), 0);
    }

    #[test]
    fn resolve_tag_name() {
        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({})).unwrap();
        assert_eq!(settings.resolve_tag_name("foo"), "foo".to_string());

        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({
            "tagNamePreference": {
                "foo": "bar",
                "virtual": "overridedefault",
                "replace": { "message": "noop", "replacement": "noop" },
                "blocked": { "message": "noop"  },
                "blocked2": false
            }
        }))
        .unwrap();
        assert_eq!(settings.resolve_tag_name("foo"), "bar".to_string());
        assert_eq!(settings.resolve_tag_name("virtual"), "overridedefault".to_string());
        assert_eq!(settings.resolve_tag_name("replace"), "noop".to_string());
        assert_eq!(settings.resolve_tag_name("blocked"), "blocked".to_string());
        assert_eq!(settings.resolve_tag_name("blocked2"), "blocked2".to_string());
    }

    #[test]
    fn list_user_defined_tag_names() {
        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({})).unwrap();
        assert_eq!(settings.list_user_defined_tag_names().len(), 0);

        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({
            "tagNamePreference": {
                "foo": "bar",
                "virtual": "overridedefault",
                "replace": { "message": "noop", "replacement": "noop" },
                "blocked": { "message": "noop"  },
                "blocked2": false
            }
        }))
        .unwrap();
        let mut preferred = settings.list_user_defined_tag_names();
        preferred.sort_unstable();
        assert_eq!(preferred, vec!["bar", "noop", "overridedefault"]);
    }

    #[test]
    fn check_blocked_tag_name() {
        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({})).unwrap();
        assert_eq!(settings.check_blocked_tag_name("foo"), None);

        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({
            "tagNamePreference": {
                "foo": false,
                "bar": { "message": "do not use bar" },
                "baz": { "message": "baz is noop now", "replacement": "noop" }
            }
        }))
        .unwrap();
        assert_eq!(
            settings.check_blocked_tag_name("foo"),
            Some(Cow::Borrowed("Unexpected tag `@foo`."))
        );
        assert_eq!(settings.check_blocked_tag_name("bar"), Some(Cow::Borrowed("do not use bar")));
        assert_eq!(settings.check_blocked_tag_name("baz"), None);
    }

    #[test]
    fn check_preferred_tag_name() {
        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({})).unwrap();
        assert_eq!(settings.check_preferred_tag_name("foo"), None);

        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({
            "tagNamePreference": {
                "foo": false,
                "bar": { "message": "do not use bar" },
                "baz": { "message": "baz is noop now", "replacement": "noop" },
                "qux": "quux"
            }
        }))
        .unwrap();
        assert_eq!(settings.check_preferred_tag_name("foo"), None,);
        assert_eq!(settings.check_preferred_tag_name("bar"), None);
        assert_eq!(settings.check_preferred_tag_name("baz"), Some("baz is noop now".into()));
        assert_eq!(
            settings.check_preferred_tag_name("qux"),
            Some("Replace tag `@qux` with `@quux`.".into())
        );
    }

    #[test]
    fn preferred_tag_name() {
        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({})).unwrap();
        assert_eq!(settings.preferred_tag_name("return"), "returns");
        assert_eq!(settings.preferred_tag_name("returns"), "returns");
        assert_eq!(settings.preferred_tag_name("prop"), "property");

        let settings = JSDocPluginSettings::deserialize(&serde_json::json!({
            "tagNamePreference": {
                "property": "prop",
                "returns": { "message": "use return", "replacement": "return" }
            }
        }))
        .unwrap();
        assert_eq!(settings.preferred_tag_name("property"), "prop");
        assert_eq!(settings.preferred_tag_name("prop"), "prop");
        assert_eq!(settings.preferred_tag_name("returns"), "return");
        assert_eq!(settings.preferred_tag_name("return"), "return");
    }
}
