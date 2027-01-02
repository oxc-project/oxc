use std::{fmt::Display, str::FromStr};

use browserslist::Version;
use cow_utils::CowUtils;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Chrome,
    Deno,
    Edge,
    Firefox,
    Hermes,
    Ie,
    Ios,
    Node,
    Opera,
    Rhino,
    Safari,
    Samsung,
    // TODO: electron to chromium
    Electron,
    // TODO: how to handle? There is a `op_mob` key below.
    OperaMobile,
    // TODO:
    Android,
    // Special Value for ESXXXX target.
    Es,
}

impl Engine {
    /// Parse format `chrome42`.
    ///
    /// # Errors
    ///
    /// * No matching target
    /// * Invalid version
    pub fn parse_name_and_version(s: &str) -> Result<(Engine, Version), String> {
        let s = s.cow_to_ascii_lowercase();
        let split_idx = s.find(|c: char| !(c.is_ascii_alphabetic() || c == '_')).unwrap_or(s.len());
        let (name, v) = s.split_at(split_idx);
        let engine = match name {
            "chrome" => Self::Chrome,
            "deno" => Self::Deno,
            "edge" => Self::Edge,
            "firefox" => Self::Firefox,
            "hermes" => Self::Hermes,
            "ie" => Self::Ie,
            "ios" => Self::Ios,
            "node" => Self::Node,
            "opera" => Self::Opera,
            "rhino" => Self::Rhino,
            "safari" => Self::Safari,
            "samsung" => Self::Samsung,
            "electron" => Self::Electron,
            "opera_mobile" => Self::OperaMobile,
            "android" => Self::Android,
            _ => return Err(format!("Invalid target '{s}'.")),
        };
        Version::from_str(v).map(|version| (engine, version)).map_err(|_| {
            String::from(
                r#"All version numbers must be in the format "X", "X.Y", or "X.Y.Z" where X, Y, and Z are non-negative integers."#,
            )
        })
    }
}

impl FromStr for Engine {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "chrome" | "and_chr" => Ok(Self::Chrome),
            "deno" => Ok(Self::Deno),
            "edge" => Ok(Self::Edge),
            "firefox" | "and_ff" => Ok(Self::Firefox),
            "hermes" => Ok(Self::Hermes),
            "ie" | "ie_mob" => Ok(Self::Ie),
            "ios" | "ios_saf" => Ok(Self::Ios),
            "node" => Ok(Self::Node),
            "opera" | "op_mob" => Ok(Self::Opera),
            "rhino" => Ok(Self::Rhino),
            "safari" => Ok(Self::Safari),
            "samsung" => Ok(Self::Samsung),
            "electron" => Ok(Self::Electron),
            "opera_mobile" => Ok(Self::OperaMobile),
            "android" => Ok(Self::Android),
            _ => Err(()),
        }
    }
}

impl Display for Engine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::Chrome => "chrome",
            Self::Deno => "deno",
            Self::Edge => "edge",
            Self::Firefox => "firefox",
            Self::Hermes => "hermes",
            Self::Ie => "ie",
            Self::Ios => "ios",
            Self::Node => "node",
            Self::Opera => "opera",
            Self::Rhino => "rhino",
            Self::Safari => "safari",
            Self::Samsung => "samsung",
            Self::Electron => "electron",
            Self::OperaMobile => "opera_mobile",
            Self::Android => "android",
            Self::Es => "es",
        };
        f.write_str(name)
    }
}

#[test]
fn test_displayed_value_is_parsable() {
    let engines = vec![
        Engine::Chrome,
        Engine::Deno,
        Engine::Edge,
        Engine::Firefox,
        Engine::Hermes,
        Engine::Ie,
        Engine::Ios,
        Engine::Node,
        Engine::Opera,
        Engine::Rhino,
        Engine::Safari,
        Engine::Samsung,
        Engine::Electron,
        Engine::OperaMobile,
        Engine::Android,
        Engine::Es,
    ];
    for engine in engines {
        // Engine::ES is handled by `ESTarget`
        if engine == Engine::Es {
            continue;
        }
        assert!(engine.to_string().parse::<Engine>().is_ok(), "\"{engine}\" should be parsable");
    }
}

#[test]
fn test_parse_name_and_version() {
    assert_eq!(Engine::parse_name_and_version("opera64"), Ok((Engine::Opera, Version(64, 0, 0))));
    assert_eq!(
        Engine::parse_name_and_version("opera_mobile64"),
        Ok((Engine::OperaMobile, Version(64, 0, 0)))
    );
    assert_eq!(
        Engine::parse_name_and_version("OPERA_MOBILE64.1"),
        Ok((Engine::OperaMobile, Version(64, 1, 0)))
    );
    assert_eq!(
        Engine::parse_name_and_version("chrome_foo"),
        Err(String::from("Invalid target 'chrome_foo'."))
    );
    assert_eq!(
        Engine::parse_name_and_version("chrome"),
        Err(String::from(
            r#"All version numbers must be in the format "X", "X.Y", or "X.Y.Z" where X, Y, and Z are non-negative integers."#
        ))
    );
}
