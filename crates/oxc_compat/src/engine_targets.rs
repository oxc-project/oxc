use std::{
    fmt::{Debug, Display},
    ops::Deref,
    str::FromStr,
};

pub use browserslist::Version;
use oxc_syntax::es_target::ESTarget;
use rustc_hash::FxHashMap;
use serde::Deserialize;

use crate::browserslist_query::BrowserslistQuery;
use crate::{babel_targets::BabelTargets, es_target::ESVersion};

use super::{
    Engine,
    es_features::{ESFeature, FEATURE_TARGETS},
};

const _: () = assert!(ESFeature::COUNT <= 64, "ESFeature has too many variants for a 64-bit mask");

/// A map of engine names to minimum supported versions.
#[derive(Default, Clone, Deserialize)]
#[serde(try_from = "BabelTargets")]
pub struct EngineTargets {
    map: FxHashMap<Engine, Version>,
    has_feature_mask: u64,
    supports_es_feature_mask: u64,
}

impl Debug for EngineTargets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("EngineTargets").field(&self.map).finish()
    }
}

impl Deref for EngineTargets {
    type Target = FxHashMap<Engine, Version>;

    fn deref(&self) -> &Self::Target {
        &self.map
    }
}

impl Display for EngineTargets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (idx, (engine, version)) in self.iter().enumerate() {
            if idx > 0 {
                f.write_str(",")?;
            }
            f.write_str(&engine.to_string())?;
            if *engine == Engine::Es {
                f.write_str(&version.0.to_string())?;
            } else {
                f.write_str(&version.to_string())?;
            }
        }
        Ok(())
    }
}

impl From<ESTarget> for EngineTargets {
    fn from(target: ESTarget) -> Self {
        Self::new(FxHashMap::from_iter([(Engine::Es, target.version())]))
    }
}

impl EngineTargets {
    pub fn new(map: FxHashMap<Engine, Version>) -> Self {
        if map.is_empty() {
            return Self::default();
        }
        let (has_feature_mask, supports_es_feature_mask) = Self::compute_masks(&map);
        Self { map, has_feature_mask, supports_es_feature_mask }
    }

    /// # Errors
    ///
    /// * Query is invalid.
    pub fn try_from_query(query: &str) -> Result<Self, String> {
        BrowserslistQuery::Single(query.to_string()).exec()
    }

    /// Returns true if all fields are empty.
    pub fn is_any_target(&self) -> bool {
        self.map.is_empty()
    }

    /// Check if the target engines support the given ES feature.
    ///
    /// Returns `true` if the feature is NOT supported (needs transformation),
    /// `false` if the feature IS supported (can be used natively).
    /// Use [`Self::supports_es_feature`] for a strict positive capability query.
    #[inline]
    pub fn has_feature(&self, feature: ESFeature) -> bool {
        (self.has_feature_mask & feature.bit()) != 0
    }

    /// Check whether every target engine is known to support the given ES feature.
    ///
    /// Unlike [`Self::has_feature`], this is a strict capability query: an empty target or an
    /// engine missing from the compatibility table is treated as unsupported.
    #[inline]
    pub fn supports_es_feature(&self, feature: ESFeature) -> bool {
        (self.supports_es_feature_mask & feature.bit()) != 0
    }

    fn compute_masks(map: &FxHashMap<Engine, Version>) -> (u64, u64) {
        let assumes_latest_edition = Self::map_assumes_latest_edition(map);
        let has_other_engine = map.keys().any(|engine| *engine != Engine::Es);

        let mut has_feature_mask = 0u64;
        let mut supports_es_feature_mask = 0u64;

        for &(feature, feature_targets) in &FEATURE_TARGETS {
            let bit = feature.bit();
            let supports = Self::supports_feature_targets(map, feature_targets, has_other_engine);
            if supports {
                supports_es_feature_mask |= bit;
            }
            if Self::needs_transform(map, feature_targets, assumes_latest_edition, supports) {
                has_feature_mask |= bit;
            }
        }

        (has_feature_mask, supports_es_feature_mask)
    }

    fn needs_transform(
        map: &FxHashMap<Engine, Version>,
        feature_targets: &[(Engine, Version)],
        assumes_latest_edition: bool,
        supports: bool,
    ) -> bool {
        let has_es_entry = feature_targets.iter().any(|(engine, _)| *engine == Engine::Es);
        // Proposals have no ES edition of their own. An unspecified target and `esnext` assume
        // the runtime will support them; concrete targets lower them until the table records
        // support.
        if !has_es_entry {
            return !assumes_latest_edition && !supports;
        }
        for &(engine, feature_version) in feature_targets {
            if let Some(target_version) = map.get(&engine) {
                let unsupported = if engine == Engine::Es {
                    target_version.0 < feature_version.0
                } else {
                    *target_version < feature_version
                };
                if unsupported {
                    return true;
                }
            }
        }
        false
    }

    /// Whether every configured target is an ES edition at least as new as `esnext`.
    ///
    /// An empty target set names no runtime, so it is treated the same as `esnext`.
    fn map_assumes_latest_edition(map: &FxHashMap<Engine, Version>) -> bool {
        map.iter().all(|(engine, version)| {
            *engine == Engine::Es && version.0 >= ESTarget::ESNext.version().0
        })
    }

    fn supports_feature_targets(
        map: &FxHashMap<Engine, Version>,
        feature_targets: &[(Engine, Version)],
        has_other_engine: bool,
    ) -> bool {
        if map.is_empty() {
            return false;
        }
        let has_es_entry = feature_targets.iter().any(|(engine, _)| *engine == Engine::Es);
        map.iter().all(|(engine, target_version)| {
            // Browser targets include an implicit `esnext`. A proposal has no ES edition, so only
            // the engines decide support. An explicitly requested older edition (`es2015,chrome100`)
            // still applies: it cannot support an unstandardized feature.
            if *engine == Engine::Es
                && !has_es_entry
                && has_other_engine
                && target_version.0 >= ESTarget::ESNext.version().0
            {
                return true;
            }
            feature_targets.iter().find(|(feature_engine, _)| feature_engine == engine).is_some_and(
                |(_, feature_version)| {
                    if *engine == Engine::Es {
                        target_version.0 >= feature_version.0
                    } else {
                        target_version >= feature_version
                    }
                },
            )
        })
    }

    /// Parses the value returned from `browserslist`.
    pub fn parse_versions(versions: Vec<(String, String)>) -> Self {
        let mut map = FxHashMap::default();
        for (engine, version) in versions {
            let Ok(engine) = Engine::from_str(&engine) else {
                continue;
            };
            let Ok(version) = Version::from_str(&version) else {
                continue;
            };
            map.entry(engine)
                .and_modify(|v| {
                    if version < *v {
                        *v = version;
                    }
                })
                .or_insert(version);
        }
        Self::new(map)
    }

    /// # Errors
    ///
    /// * When the query failed to parse.
    pub fn from_target(s: &str) -> Result<Self, String> {
        if s.contains(',') {
            Self::from_target_list(&s.split(',').collect::<Vec<_>>())
        } else {
            Self::from_target_list(&[s])
        }
    }

    /// # Errors
    ///
    /// * When the query failed to parse.
    pub fn from_target_list<S: AsRef<str>>(list: &[S]) -> Result<Self, String> {
        let mut es_target = None;
        let mut map = FxHashMap::default();

        for s in list {
            let s = s.as_ref();
            // Parse `esXXXX`.
            if let Ok(target) = ESTarget::from_str(s) {
                if let Some(target) = es_target {
                    return Err(format!("'{target}' is already specified."));
                }
                es_target = Some(target);
            } else {
                // Parse `chromeXX`, `edgeXX` etc.
                let (engine, version) = Engine::parse_name_and_version(s)?;
                if map.insert(engine, version).is_some() {
                    return Err(format!("'{s}' is already specified."));
                }
            }
        }
        map.insert(Engine::Es, es_target.unwrap_or(ESTarget::default()).version());
        Ok(Self::new(map))
    }
}

#[test]
fn test_displayed_value_is_parsable() {
    let target = EngineTargets::new(FxHashMap::from_iter([
        (Engine::Chrome, Version(139, 0, 0)),
        (Engine::Deno, Version(2, 5, 1)),
        (Engine::Es, Version(2024, 0, 0)),
    ]));
    let s = target.to_string();
    let parsed = EngineTargets::from_target(&s).unwrap();
    assert_eq!(target.map, parsed.map);
}

#[test]
fn test_standard_decorators_follow_target() {
    // No target and `esnext` assume the runtime supports proposals.
    for target in [None, Some("esnext")] {
        let targets = match target {
            Some(target) => EngineTargets::from_target(target).unwrap(),
            None => EngineTargets::default(),
        };
        assert!(!targets.has_feature(ESFeature::StandardDecorators), "{target:?}");
        assert!(!targets.supports_es_feature(ESFeature::StandardDecorators), "{target:?}");
    }
    // Concrete targets lower until the table records support.
    for target in [
        "es2015",
        "es2026",
        "safari16",
        "chrome999",
        "es2022,node16",
        "es2015,chrome999",
        "esnext,chrome999",
    ] {
        let targets = EngineTargets::from_target(target).unwrap();
        assert!(targets.has_feature(ESFeature::StandardDecorators), "{target}");
        assert!(!targets.supports_es_feature(ESFeature::StandardDecorators), "{target}");
    }

    // Engine maps from browserslist or Babel need not contain an ES edition.
    for engine in [Engine::Chrome, Engine::Rhino] {
        let targets = EngineTargets::new(FxHashMap::from_iter([(engine, Version(999, 0, 0))]));
        assert!(targets.has_feature(ESFeature::StandardDecorators), "{engine:?}");
        assert!(!targets.supports_es_feature(ESFeature::StandardDecorators), "{engine:?}");
    }

    // Standardized features keep their ES edition requirements.
    for (target, needs_transform) in [("es2019", true), ("es2020", false), ("esnext", false)] {
        let targets = EngineTargets::from_target(target).unwrap();
        assert_eq!(
            targets.has_feature(ESFeature::ES2020OptionalChaining),
            needs_transform,
            "{target}"
        );
        assert_eq!(
            targets.supports_es_feature(ESFeature::ES2020OptionalChaining),
            !needs_transform,
            "{target}"
        );
    }
}

#[test]
fn test_proposal_support_respects_explicit_edition() {
    // A proposal recorded as supported by an engine, but without an ES edition.
    let proposal = [(Engine::Chrome, Version(100, 0, 0))];

    for (target, supported) in [
        ("chrome100", true),
        ("esnext,chrome100", true),
        ("chrome99", false),
        ("esnext", false),
        ("es2015,chrome100", false),
        ("es2024,chrome100", false),
        ("es2015", false),
    ] {
        let targets = EngineTargets::from_target(target).unwrap();
        let has_other_engine = targets.keys().any(|engine| *engine != Engine::Es);
        assert_eq!(
            EngineTargets::supports_feature_targets(&targets.map, &proposal, has_other_engine),
            supported,
            "{target}"
        );
    }

    // Engine maps from browserslist or Babel need not contain an ES edition.
    let chrome = EngineTargets::new(FxHashMap::from_iter([(Engine::Chrome, Version(100, 0, 0))]));
    assert!(EngineTargets::supports_feature_targets(&chrome.map, &proposal, true));
}

#[test]
fn test_supports_es_feature() {
    use crate::ESFeature::{
        ES2015ArrowFunctions, ES2015RegExpConstructorCanAlterFlags, ES2020OptionalChaining,
    };

    assert!(!EngineTargets::default().supports_es_feature(ES2015ArrowFunctions));

    assert!(
        EngineTargets::from_target("es2015").unwrap().supports_es_feature(ES2015ArrowFunctions)
    );
    assert!(
        EngineTargets::from_target("esnext").unwrap().supports_es_feature(ES2020OptionalChaining)
    );
    assert!(
        !EngineTargets::from_target("es2019").unwrap().supports_es_feature(ES2020OptionalChaining)
    );
    assert!(
        EngineTargets::from_target("es2020").unwrap().supports_es_feature(ES2020OptionalChaining)
    );

    // Browser targets also contain an implicit `esnext`. All configured engines must support the
    // feature, regardless of compatibility-table iteration order.
    assert!(
        !EngineTargets::from_target("chrome90")
            .unwrap()
            .supports_es_feature(ES2020OptionalChaining)
    );
    assert!(
        EngineTargets::from_target("chrome91").unwrap().supports_es_feature(ES2020OptionalChaining)
    );

    assert!(
        !EngineTargets::from_target("chrome48")
            .unwrap()
            .supports_es_feature(ES2015RegExpConstructorCanAlterFlags)
    );
    assert!(
        EngineTargets::from_target("chrome49")
            .unwrap()
            .supports_es_feature(ES2015RegExpConstructorCanAlterFlags)
    );

    // Missing compatibility data is not proof of support.
    let rhino = EngineTargets::new(FxHashMap::from_iter([(Engine::Rhino, Version(1, 7, 15))]));
    assert!(!rhino.supports_es_feature(ES2020OptionalChaining));
}

#[test]
fn test_has_feature_checks_all_configured_engines() {
    use crate::ESFeature::{
        ES5MemberExpressionLiterals, ES5PropertyLiterals, ES5ReservedWords, ES2020OptionalChaining,
        ES2027ExplicitResourceManagement,
    };

    // Browser targets include an implicit `esnext`, which must not mask an unsupported browser.
    assert!(
        EngineTargets::from_target("edge120")
            .unwrap()
            .has_feature(ES2027ExplicitResourceManagement)
    );
    assert!(
        !EngineTargets::from_target("edge134")
            .unwrap()
            .has_feature(ES2027ExplicitResourceManagement)
    );
    // Explicit resource management is expected in ES2027, not ES2026.
    assert!(
        EngineTargets::from_target("es2026").unwrap().has_feature(ES2027ExplicitResourceManagement)
    );
    assert!(
        !EngineTargets::from_target("es2027")
            .unwrap()
            .has_feature(ES2027ExplicitResourceManagement)
    );
    assert!(
        !EngineTargets::from_target("esnext")
            .unwrap()
            .has_feature(ES2027ExplicitResourceManagement)
    );
    assert!(EngineTargets::from_target("ie8").unwrap().has_feature(ES5PropertyLiterals));
    assert!(!EngineTargets::from_target("ie9").unwrap().has_feature(ES5PropertyLiterals));
    assert!(EngineTargets::from_target("ie8").unwrap().has_feature(ES5MemberExpressionLiterals));
    assert!(EngineTargets::from_target("ie8").unwrap().has_feature(ES5ReservedWords));

    assert!(EngineTargets::from_target("chrome90").unwrap().has_feature(ES2020OptionalChaining));
    assert!(!EngineTargets::from_target("chrome91").unwrap().has_feature(ES2020OptionalChaining));
    assert!(
        EngineTargets::from_target("es2020,chrome50").unwrap().has_feature(ES2020OptionalChaining)
    );
    assert!(
        EngineTargets::from_target("es2015,chrome100").unwrap().has_feature(ES2020OptionalChaining)
    );
    assert!(
        !EngineTargets::from_target("es2020,chrome91").unwrap().has_feature(ES2020OptionalChaining)
    );
}

#[test]
fn test_bitmask_matches_direct_computation() {
    assert_eq!(FEATURE_TARGETS.len(), ESFeature::COUNT);
    assert_eq!(
        EngineTargets::from(ESTarget::ES2020).map,
        EngineTargets::from_target("es2020").unwrap().map
    );

    let cases = [
        EngineTargets::default(),
        EngineTargets::from(ESTarget::ES2015),
        EngineTargets::from_target("es2015").unwrap(),
        EngineTargets::from_target("es2019").unwrap(),
        EngineTargets::from_target("es2020").unwrap(),
        EngineTargets::from_target("es2022").unwrap(),
        EngineTargets::from_target("esnext").unwrap(),
        EngineTargets::from_target("chrome50").unwrap(),
        EngineTargets::from_target("chrome90").unwrap(),
        EngineTargets::from_target("chrome91").unwrap(),
        EngineTargets::from_target("edge120").unwrap(),
        EngineTargets::from_target("edge134").unwrap(),
        EngineTargets::from_target("ie8").unwrap(),
        EngineTargets::from_target("es2020,chrome50").unwrap(),
        EngineTargets::from_target("es2015,chrome100").unwrap(),
        EngineTargets::from_target("es2020,edge88,firefox78,chrome87,safari14").unwrap(),
        EngineTargets::new(FxHashMap::from_iter([(Engine::Rhino, Version(1, 7, 15))])),
        EngineTargets::new(FxHashMap::from_iter([(Engine::Chrome, Version(100, 0, 0))])),
    ];

    for targets in cases {
        let assumes_latest_edition = EngineTargets::map_assumes_latest_edition(&targets.map);
        let has_other_engine = targets.keys().any(|engine| *engine != Engine::Es);
        for &(feature, feature_targets) in &FEATURE_TARGETS {
            let expected_supports = EngineTargets::supports_feature_targets(
                &targets.map,
                feature_targets,
                has_other_engine,
            );
            assert_eq!(
                targets.supports_es_feature(feature),
                expected_supports,
                "{targets} {feature:?}"
            );

            let expected_has_feature = !targets.is_any_target()
                && EngineTargets::needs_transform(
                    &targets.map,
                    feature_targets,
                    assumes_latest_edition,
                    expected_supports,
                );
            assert_eq!(targets.has_feature(feature), expected_has_feature, "{targets} {feature:?}");
        }
    }
}
