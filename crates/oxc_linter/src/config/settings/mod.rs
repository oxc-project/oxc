mod jest;
pub mod jsdoc;
mod jsx_a11y;
mod next;
mod react;
pub mod vitest;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize, Serializer, ser::Error};

use self::{
    jest::JestPluginSettings, jsdoc::JSDocPluginSettings, jsx_a11y::JSXA11yPluginSettings,
    next::NextPluginSettings, react::ReactPluginSettings, vitest::VitestPluginSettings,
};

pub use self::react::ReactVersion;

/// # Oxlint Plugin Settings
///
/// Configure the behavior of linter plugins.
///
/// Here's an example if you're using Next.js in a monorepo:
///
/// ```json
/// {
///   "settings": {
///     "next": {
///       "rootDir": "apps/dashboard/"
///     },
///     "react": {
///       "linkComponents": [
///         { "name": "Link", "linkAttribute": "to" }
///       ]
///     },
///     "jsx-a11y": {
///       "components": {
///         "Link": "a",
///         "Button": "button"
///       }
///     }
///   }
/// }
/// ```
#[derive(Debug, Clone, Serialize, Default, JsonSchema, PartialEq)]
pub struct OxlintSettings {
    #[serde(skip)]
    pub json: Option<OxlintSettingsJson>,

    #[serde(default)]
    #[serde(rename = "jsx-a11y")]
    pub jsx_a11y: JSXA11yPluginSettings,

    #[serde(default)]
    pub next: NextPluginSettings,

    #[serde(default)]
    pub react: ReactPluginSettings,

    #[serde(default)]
    pub jsdoc: JSDocPluginSettings,

    #[serde(default)]
    pub vitest: VitestPluginSettings,

    #[serde(default)]
    pub jest: JestPluginSettings,
}

#[derive(Deserialize, Default)]
// A private struct to deserialize well-known settings from parsed, merged, or extended JSON.
struct WellKnownOxlintSettings {
    #[serde(default)]
    #[serde(rename = "jsx-a11y")]
    pub jsx_a11y: JSXA11yPluginSettings,

    #[serde(default)]
    pub next: NextPluginSettings,

    #[serde(default)]
    pub react: ReactPluginSettings,

    #[serde(default)]
    pub jsdoc: JSDocPluginSettings,

    #[serde(default)]
    pub vitest: VitestPluginSettings,

    #[serde(default)]
    pub jest: JestPluginSettings,
}

pub type OxlintSettingsJson = serde_json::Map<String, serde_json::Value>;

impl<'de> Deserialize<'de> for OxlintSettings {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let raw_value = serde_json::Value::deserialize(deserializer)?;

        let well_known_settings =
            WellKnownOxlintSettings::deserialize(&raw_value).map_err(serde::de::Error::custom)?;

        let arbitrary_settings =
            if let serde_json::Value::Object(json) = raw_value { Some(json) } else { None };

        Ok(OxlintSettings {
            json: arbitrary_settings,
            jsx_a11y: well_known_settings.jsx_a11y,
            next: well_known_settings.next,
            react: well_known_settings.react,
            jsdoc: well_known_settings.jsdoc,
            vitest: well_known_settings.vitest,
            jest: well_known_settings.jest,
        })
    }
}

impl OxlintSettings {
    pub(super) fn serialize_with_custom<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let Some(json) = &self.json else {
            return self.serialize(serializer);
        };
        let builtin = serde_json::to_value(self).map_err(S::Error::custom)?;
        let builtin = builtin.as_object().ok_or_else(|| {
            S::Error::custom("Expected built-in settings to serialize as an object")
        })?;
        // Keep normalized built-in values while retaining custom keys at every object level.
        deep_merge(builtin, json).serialize(serializer)
    }

    // Note: We don't merge settings in overrides at present.
    // So this is dead code, but keeping it for now, as we may want to enable merging settings in the future.
    #[expect(dead_code)]
    /// Mutates `settings_to_override` by reading from `self`.
    fn override_settings(&self, settings_to_override: &mut OxlintSettings) {
        // If `None`, `self` has nothing configured, so we don't need to mutate `settings_to_override` at all.
        if let Some(self_json) = &self.json {
            if let Some(override_json) = &settings_to_override.json {
                let json = deep_merge(self_json, override_json);
                match serde_json::from_value::<WellKnownOxlintSettings>(serde_json::Value::Object(
                    json.clone(),
                )) {
                    Ok(well_known_settings) => {
                        settings_to_override.json = Some(json);
                        settings_to_override.jsx_a11y = well_known_settings.jsx_a11y;
                        settings_to_override.next = well_known_settings.next;
                        settings_to_override.react = well_known_settings.react;
                        settings_to_override.jsdoc = well_known_settings.jsdoc;
                        settings_to_override.vitest = well_known_settings.vitest;
                        settings_to_override.jest = well_known_settings.jest;
                    }
                    Err(e) => {
                        panic!("Failed to parse override settings: {e:?}");
                    }
                }
            } else {
                settings_to_override.json = Some(self_json.clone());
                settings_to_override.jsx_a11y = self.jsx_a11y.clone();
                settings_to_override.next = self.next.clone();
                settings_to_override.react = self.react.clone();
                settings_to_override.jsdoc = self.jsdoc.clone();
                settings_to_override.vitest = self.vitest.clone();
                settings_to_override.jest = self.jest.clone();
            }
        }
    }
}

fn deep_merge(a: &OxlintSettingsJson, b: &OxlintSettingsJson) -> OxlintSettingsJson {
    let mut result = b.clone();

    for (key, a_value) in a {
        match (a_value, result.get(key)) {
            (serde_json::Value::Object(self_obj), Some(serde_json::Value::Object(other_obj))) => {
                let merged_obj = deep_merge(self_obj, other_obj);
                result.insert(key.clone(), serde_json::Value::Object(merged_obj));
            }
            (self_val, _) => {
                // Either other doesn't have this key, or one of them is not an object
                // In both cases, use self's value
                result.insert(key.clone(), self_val.clone());
            }
        }
    }

    result
}

#[cfg(test)]
mod test {
    use std::borrow::Cow;

    use serde::Deserialize;

    use oxc_str::CompactStr;

    use super::OxlintSettings;
    use crate::config::Oxlintrc;
    use crate::config::settings::react::ComponentAttrs;

    fn as_attrs<S: Into<CompactStr>, I: IntoIterator<Item = S>>(
        attrs: I,
    ) -> ComponentAttrs<'static> {
        ComponentAttrs::from(Cow::Owned(attrs.into_iter().map(Into::into).collect()))
    }

    #[test]
    fn test_parse_settings() {
        let settings = OxlintSettings::deserialize(&serde_json::json!({
            "jsx-a11y": {
                "polymorphicPropName": "role",
                "components": {
                    "Link": "Anchor",
                    "Link2": "Anchor2"
                }
            },
            "next": {
                "rootDir": "app"
            },
            "react": {
                "formComponents": [
                    "CustomForm",
                    {"name": "SimpleForm", "formAttribute": "endpoint"},
                    {"name": "Form", "formAttribute": ["registerEndpoint", "loginEndpoint"]},
                ],
                "linkComponents": [
                    "Hyperlink",
                    {"name": "MyLink", "linkAttribute": "to"},
                    {"name": "Link", "linkAttribute": ["to", "href"]},
                ]
            }
        }))
        .unwrap();

        assert_eq!(settings.jsx_a11y.polymorphic_prop_name, Some("role".into()));
        assert_eq!(settings.jsx_a11y.components.get("Link"), Some(&"Anchor".into()));
        assert!(settings.next.get_root_dirs().contains(&"app".to_string()));
        assert_eq!(
            settings.react.get_form_component_attrs("CustomForm").unwrap(),
            as_attrs::<CompactStr, _>(vec![])
        );
        assert_eq!(
            settings.react.get_form_component_attrs("SimpleForm").unwrap(),
            as_attrs(["endpoint"])
        );
        assert_eq!(
            settings.react.get_form_component_attrs("Form").unwrap(),
            as_attrs(["registerEndpoint", "loginEndpoint"])
        );
        assert_eq!(
            settings.react.get_link_component_attrs("Link").unwrap(),
            as_attrs(["to", "href"])
        );
        assert_eq!(settings.react.get_link_component_attrs("Noop"), None);
    }

    #[test]
    fn test_parse_settings_default() {
        let settings = OxlintSettings::default();
        assert!(settings.jsx_a11y.polymorphic_prop_name.is_none());
        assert!(settings.jsx_a11y.components.is_empty());
        assert!(settings.jsx_a11y.attributes.is_empty());
    }

    #[test]
    fn test_parse_jsx_a11y_attributes() {
        let settings = OxlintSettings::deserialize(&serde_json::json!({
            "jsx-a11y": {
                "attributes": {
                    "for": ["htmlFor", "for"],
                    "class": ["className"]
                }
            }
        }))
        .unwrap();

        let for_attrs = &settings.jsx_a11y.attributes["for"];
        assert_eq!(for_attrs.len(), 2);
        assert_eq!(for_attrs[0], "htmlFor");
        assert_eq!(for_attrs[1], "for");

        let class_attrs = &settings.jsx_a11y.attributes["class"];
        assert_eq!(class_attrs.len(), 1);
        assert_eq!(class_attrs[0], "className");

        assert_eq!(settings.jsx_a11y.attributes.get("nonexistent"), None);
    }

    #[test]
    fn test_parse_jsx_a11y_attributes_empty() {
        let settings = OxlintSettings::deserialize(&serde_json::json!({
            "jsx-a11y": {
                "attributes": {}
            }
        }))
        .unwrap();

        assert!(settings.jsx_a11y.attributes.is_empty());
    }

    #[test]
    fn test_serialize_custom_settings() {
        let raw = serde_json::json!({
            "custom": { "nested": [null, true, 42, "value", { "key": "value" }] },
            "globalSetting": false,
            "react": { "custom": { "enabled": true } },
            "jest": { "version": "20.1.23", "custom": ["value"] }
        });
        let settings: OxlintSettings = serde_json::from_value(raw.clone()).unwrap();
        let mut expected = serde_json::to_value(&settings).unwrap();
        expected["custom"] = raw["custom"].clone();
        expected["globalSetting"] = raw["globalSetting"].clone();
        expected["react"]["custom"] = raw["react"]["custom"].clone();
        expected["jest"]["custom"] = raw["jest"]["custom"].clone();

        let config = Oxlintrc { settings, ..Oxlintrc::default() };
        let printed = serde_json::to_value(&config).unwrap();
        assert_eq!(printed["settings"], expected);
        assert_eq!(printed["settings"]["jest"]["version"], 20);
        assert_eq!(serde_json::to_value(&config.settings.json).unwrap(), raw);
    }

    #[test]
    fn test_extra_fields() {
        let json_value = serde_json::json!({
            "jsx-a11y": { "polymorphicPropName": "role" },
            "unknown-plugin": { "setting": "value" },
            "globalSetting": "value"
        });

        let settings = OxlintSettings::deserialize(&json_value).unwrap();

        // Known fields are parsed correctly
        assert_eq!(settings.jsx_a11y.polymorphic_prop_name, Some("role".into()));

        // Raw JSON preserves all fields (known and unknown)
        let raw_json = settings.json.unwrap();
        assert_eq!(raw_json["jsx-a11y"]["polymorphicPropName"], "role");
        assert_eq!(raw_json["unknown-plugin"]["setting"], "value");
        assert_eq!(raw_json["globalSetting"], "value");
    }

    #[test]
    fn test_integer_jest_version_settings() {
        let json_value = serde_json::json!({
            "jest": {
                "version": 20
            }
        });

        let settings = OxlintSettings::deserialize(&json_value).unwrap();

        assert_eq!(settings.jest.version, Some(20));

        let raw_json = settings.json.unwrap();
        assert_eq!(raw_json["jest"]["version"], 20);
    }

    #[test]
    fn test_major_version_jest_as_string_settings() {
        let json_value = serde_json::json!({
            "jest": {
                "version": "20"
            }
        });

        let settings = OxlintSettings::deserialize(&json_value).unwrap();

        assert_eq!(settings.jest.version, Some(20));

        let raw_json = settings.json.unwrap();
        assert_eq!(raw_json["jest"]["version"], "20");
    }

    #[test]
    fn test_jest_semver_settings() {
        let json_value = serde_json::json!({
            "jest": {
                "version": "20.1.23"
            }
        });

        let settings = OxlintSettings::deserialize(&json_value).unwrap();

        assert_eq!(settings.jest.version, Some(20));

        let raw_json = settings.json.unwrap();
        assert_eq!(raw_json["jest"]["version"], "20.1.23");
    }

    #[test]
    fn test_jest_semver_prefixed_with_v_settings() {
        let json_value = serde_json::json!({
            "jest": {
                "version": "v23.12.3"
            }
        });

        let settings = OxlintSettings::deserialize(&json_value).unwrap();

        assert_eq!(settings.jest.version, Some(23));

        let raw_json = settings.json.unwrap();
        assert_eq!(raw_json["jest"]["version"], "v23.12.3");
    }

    #[test]
    fn test_jest_global_package_settings() {
        let settings = OxlintSettings::deserialize(&serde_json::json!({})).unwrap();
        assert_eq!(settings.jest.global_package(), "@jest/globals");

        let json_value = serde_json::json!({
            "jest": {
                "globalPackage": "bun:test"
            }
        });

        let settings = OxlintSettings::deserialize(&json_value).unwrap();

        assert_eq!(settings.jest.global_package(), "bun:test");

        let raw_json = settings.json.unwrap();
        assert_eq!(raw_json["jest"]["globalPackage"], "bun:test");
    }

    #[test]
    fn test_negative_integer_jest_version_fail() {
        let json_value = serde_json::json!({
            "jest": {
                "version": -1
            }
        });

        OxlintSettings::deserialize(&json_value).expect_err("Jest Version cannot be negative");
    }
}
