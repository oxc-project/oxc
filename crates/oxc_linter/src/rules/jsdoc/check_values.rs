use std::borrow::Cow;

use schemars::JsonSchema;
use serde::Deserialize;

use oxc_allocator::Allocator;
use oxc_ast::ast::{CommentContent, Statement};
use oxc_diagnostics::OxcDiagnostic;
use oxc_ecmascript::StringToNumber;
use oxc_macros::declare_oxc_lint;
use oxc_parser::Source;
use oxc_semantic::JSDoc;
use oxc_span::{SourceType, Span};

use crate::{
    config::JSDocMode,
    context::LintContext,
    rule::{DefaultRuleConfig, Rule},
    utils::{should_ignore_as_internal, should_ignore_as_private},
};

#[derive(Debug, Default, Clone, Deserialize)]
pub struct CheckValues(Box<CheckValuesConfig>);

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct CheckValuesConfig {
    /// Limit `@author` values to this list. By default any nonempty author is valid.
    allowed_authors: Option<Vec<String>>,
    /// Use a list of allowed licenses instead of SPDX expressions, or true to allow any nonempty license.
    allowed_licenses: Option<AllowedLicenses>,
    /// Match license text with a regular expression. The first capture group, if present,
    /// selects the license within each match. By default only the first line is checked.
    #[schemars(with = "String")]
    license_pattern: Option<LicensePattern>,
    /// Require `@variation` to be a positive integer.
    numeric_only_variation: bool,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(untagged)]
enum AllowedLicenses {
    Any(bool),
    List(Vec<String>),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "String")]
struct LicensePattern {
    regex: regress::Regex,
    sticky: bool,
}

impl TryFrom<String> for LicensePattern {
    type Error = regress::Error;

    fn try_from(pattern: String) -> Result<Self, Self::Error> {
        let (source, flags) = pattern
            .strip_prefix('/')
            .and_then(|s| s.rsplit_once('/'))
            .filter(|(_, flags)| flags.chars().all(|c| "gimyvus".contains(c)))
            .unwrap_or((&pattern, ""));
        let regex = regress::Regex::with_flags(source, if flags.is_empty() { "v" } else { flags })?;
        Ok(Self { regex, sticky: flags.contains('y') })
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Checks the values of `@version`, `@since`, `@kind`, `@license` and `@author` tags.
    /// In TypeScript mode it also checks `@import` declarations. Optionally requires
    /// positive integers for `@variation`.
    ///
    /// ### Why is this bad?
    ///
    /// Documentation tools may misinterpret invalid version numbers, license
    /// expressions and symbol kinds. A malformed import can leave types unresolved.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```js
    /// /**
    ///  * @since 2.1
    ///  * @kind method
    ///  */
    /// function read() {}
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```js
    /// /**
    ///  * @since 2.1.0
    ///  * @kind function
    ///  */
    /// function read() {}
    /// ```
    CheckValues,
    jsdoc,
    suspicious,
    recommended,
    config = CheckValuesConfig,
    version = "next",
    short_description = "Check the values of JSDoc tags.",
);

const KINDS: [&str; 11] = [
    "class",
    "constant",
    "event",
    "external",
    "file",
    "function",
    "member",
    "mixin",
    "module",
    "namespace",
    "typedef",
];

impl Rule for CheckValues {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn run_once(&self, ctx: &LintContext) {
        let settings = &ctx.settings().jsdoc;
        let tags = ["version", "since", "kind", "variation", "license", "author", "import"]
            .map(|kind| (settings.resolve_tag_name(kind), kind));

        for comment in ctx.semantic().comments() {
            if !matches!(comment.content, CommentContent::Jsdoc | CommentContent::JsdocLegal) {
                continue;
            }
            let span = comment.content_span().shrink_left(1);
            let raw = ctx.source_range(span);
            // Avoid parsing common blocks that contain only parameter and return tags.
            if !raw.starts_with(char::is_whitespace)
                || !raw
                    .split('@')
                    .skip(1)
                    .any(|text| tags.iter().any(|(name, _)| text.starts_with(name)))
            {
                continue;
            }
            let jsdoc = JSDoc::new(raw, span);
            if should_ignore_as_internal(&jsdoc, settings)
                || should_ignore_as_private(&jsdoc, settings)
            {
                continue;
            }

            for tag in jsdoc.tags() {
                let name = tag.kind.parsed();
                let Some(&(_, kind)) = tags.iter().find(|(target, _)| *target == name) else {
                    continue;
                };
                if (kind == "variation" && !self.0.numeric_only_variation)
                    || (kind == "import" && settings.mode != JSDocMode::TypeScript)
                {
                    continue;
                }
                let span = tag.kind.span;
                if let Some(message) = settings.blocked_tag_message(name, "") {
                    let reason = if message.is_empty() {
                        format!("Unexpected tag `@{name}`")
                    } else {
                        message.to_string()
                    };
                    ctx.diagnostic(OxcDiagnostic::warn(reason).with_label(span));
                    continue;
                }
                let body = ctx.source_range(tag.comment().span);
                // A custom tag has a name field before its description in comment-parser.
                let body = if name != kind && kind != "import" {
                    ctx.source_range(tag.type_name_comment().2.span)
                } else if !matches!(kind, "import" | "license")
                    && body.trim_start().starts_with('{')
                {
                    ctx.source_range(tag.type_comment().1.span)
                } else {
                    body
                };
                let value = tag_description(body);
                if kind == "license" {
                    self.check_license(name, &value, span, ctx);
                } else if let Some(message) = self.invalid_value(kind, name, &value) {
                    ctx.diagnostic(OxcDiagnostic::warn(message).with_label(span));
                }
            }
        }
    }
}

impl CheckValues {
    fn invalid_value(&self, kind: &str, name: &str, description: &str) -> Option<String> {
        let value = description.trim();
        if kind == "import" {
            return (!value.is_empty() && !is_valid_import(value))
                .then(|| "Bad @import tag".to_string());
        }
        if value.is_empty() {
            return Some(format!("Missing JSDoc @{name} value."));
        }

        let invalid = || format!("Invalid JSDoc @{name}: \"{description}\"");
        match kind {
            "version" | "since" if !is_valid_version(value) => Some(format!("{}.", invalid())),
            "kind" if !KINDS.contains(&value) => {
                Some(format!("{}; must be one of: {}.", invalid(), KINDS.join(", ")))
            }
            "variation" => {
                let number = value.string_to_number();
                (number <= 0.0 || number.fract() != 0.0).then(|| format!("{}.", invalid()))
            }
            "author" => {
                let authors = self.0.allowed_authors.as_ref()?;
                (!authors.iter().any(|author| author == value))
                    .then(|| format!("{}; expected one of {}.", invalid(), authors.join(", ")))
            }
            _ => None,
        }
    }

    fn check_license(&self, name: &str, value: &str, span: Span, ctx: &LintContext) {
        let check = |license: &str| {
            if let Some(message) = self.invalid_license(name, license) {
                ctx.diagnostic(OxcDiagnostic::warn(message).with_label(span));
            }
        };
        let Some(pattern) = &self.0.license_pattern else {
            check(value.lines().next().unwrap_or_default());
            return;
        };
        let mut end = 0;
        let mut matched = false;
        for capture in pattern.regex.find_iter(value) {
            if pattern.sticky && capture.start() != end {
                break;
            }
            end = capture.end();
            let license = &value[capture
                .group(1)
                .filter(|range| !range.is_empty())
                .unwrap_or_else(|| capture.range())];
            // Ignore the trailing empty match of a pattern such as .*.
            if matched && license.trim().is_empty() {
                break;
            }
            matched |= !license.is_empty();
            check(license);
        }
    }

    fn invalid_license(&self, name: &str, license: &str) -> Option<String> {
        if license.trim().is_empty() {
            return Some(format!("Missing JSDoc @{name} value."));
        }
        let expected = match &self.0.allowed_licenses {
            Some(AllowedLicenses::Any(true)) => return None,
            Some(AllowedLicenses::List(licenses)) => {
                if licenses.iter().any(|item| item == license) {
                    return None;
                }
                format!("one of {}", licenses.join(", "))
            }
            _ => {
                // spdx-expression-parse accepts legacy identifiers such as GPL-2.0.
                let mode = spdx::ParseMode {
                    allow_deprecated: true,
                    allow_postfix_plus_on_gpl: true,
                    ..spdx::ParseMode::STRICT
                };
                if spdx::Expression::parse_mode(license, mode).is_ok() {
                    return None;
                }
                "SPDX expression: https://spdx.org/licenses/".to_string()
            }
        };
        Some(format!("Invalid JSDoc @{name}: \"{license}\"; expected {expected}."))
    }
}

// Only continuation lines have a JSDoc margin. The first '*' in
// '@import * as Lib from "lib"' belongs to the value.
fn tag_description(body: &str) -> Cow<'_, str> {
    let mut lines = body.lines().peekable();
    let first = lines.next().unwrap_or_default();
    let first = first.strip_prefix(char::is_whitespace).unwrap_or(first);
    let mut description = Cow::Borrowed(first);
    while let Some(line) = lines.next() {
        let line = line.trim_start();
        let line = line.strip_prefix('*').unwrap_or(line);
        let line = line.strip_prefix(char::is_whitespace).unwrap_or(line);
        if line.trim().is_empty() && lines.peek().is_none() {
            break;
        }
        description.to_mut().push('\n');
        description.to_mut().push_str(line);
    }
    description
}

fn is_valid_version(value: &str) -> bool {
    // node-semver accepts a leading 'v' and limits numeric components to safe JS integers.
    const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;
    value.len() <= 256
        && semver::Version::parse(value.strip_prefix('v').unwrap_or(value))
            .is_ok_and(|v| v.major.max(v.minor).max(v.patch) <= MAX_SAFE_INTEGER)
}

fn is_valid_import(value: &str) -> bool {
    let allocator = Allocator::default();
    let source = format!("import {value}");
    let parsed = Source::from_str(&source, SourceType::ts(), &allocator).parse();
    parsed.diagnostics.is_empty()
        && matches!(parsed.program.body.as_slice(), [Statement::ImportDeclaration(_)])
}

#[test]
fn test() {
    use crate::tester::Tester;
    use serde_json::json;

    // eslint-plugin-jsdoc 65.0.1, test/rules/assertions/checkValues.js
    let pass = vec![
        (
            "\n      /**\n       * @version 3.4.1\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @version      3.4.1\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @since 3.4.1\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @since      3.4.1\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @license MIT\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @license MIT\n       * Some extra text...\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @license (MIT OR GPL-2.0)\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @license FOO\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"allowedLicenses":["FOO","BAR","BAX"]}])),
            None,
        ),
        (
            "\n      /**\n       * @license FOO\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"allowedLicenses":true}])),
            None,
        ),
        (
            "\n      /**\n       * @license MIT\n       * Some extra text\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"licensePattern":"[^\n]*"}])),
            None,
        ),
        (
            "\n      /**\n       * @author Gajus Kuizinas\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @author Brett Zamir\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"allowedAuthors":["Gajus Kuizinas","golopot","Brett Zamir"]}])),
            None,
        ),
        (
            "\n      /**\n       * @variation 3\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"numericOnlyVariation":true}])),
            None,
        ),
        (
            "\n      /**\n       * @variation abc\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @module test\n       * @license MIT\r\n       */\n      'use strict';\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @kind function\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @license license-prefix MIT\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"licensePattern":"(?<=license-prefix )MIT|GPL3.0"}])),
            None,
        ),
        (
            "\n      /**\n       * @license\n       * Copyright 2022\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"licensePattern":"^([^\n]+)(?!\nCopyright)"}])),
            None,
        ),
        (
            "\n      /**\n       * @license MIT\n       * Copyright 2022\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"licensePattern":"^([^\n]+)\nCopyright"}])),
            None,
        ),
        (
            "\n        /**\n         * @import LinterDef, { Sth as Something, Another as Another2 } from \"eslint\"\n         */\n        /**\n         * @import { Linter } from \"eslint\"\n         */\n        /**\n         * @import LinterDefault from \"eslint\"\n         */\n        /**\n         * @import {Linter as Lintee} from \"eslint\"\n         */\n        /**\n         * @import * as Linters from \"eslint\"\n         */\n      ",
            None,
            None,
        ),
        (
            "\n      /** @import { ReactNode } from 'react' */\n\n      /** @type {ReactNode} */\n      export const TEST = null\n      ",
            None,
            None,
        ),
        ("/** @version v1.2.3-beta.1+build */", None, None),
        (
            "/** @license Reference: MIT */",
            Some(json!([{"licensePattern": "/reference: (\\w+)/i", "allowedLicenses": ["MIT"]}])),
            None,
        ),
        ("/** @variation 1e2 */", Some(json!([{"numericOnlyVariation":true}])), None),
        (
            "/** @private\n * @since 1.2\n */",
            None,
            Some(json!({"settings":{"jsdoc":{"ignorePrivate":true}}})),
        ),
        (
            "/** @internal\n * @since 1.2\n */",
            None,
            Some(json!({"settings":{"jsdoc":{"ignoreInternal":true}}})),
        ),
        ("/** @import Missing */", None, Some(json!({"settings":{"jsdoc":{"mode":"jsdoc"}}}))),
        (
            "/** @version 1.0 */",
            None,
            Some(json!({"settings":{"jsdoc":{"tagNamePreference":{"version":"ver"}}}})),
        ),
        ("/** @import {type Foo} from 'pkg' */", None, None),
    ];

    let fail = vec![
        (
            "\n      /**\n       * @version\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @version 3.1\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @kind\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @kind -3\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @variation -3\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"numericOnlyVariation":true}])),
            None,
        ),
        (
            "\n      /**\n       * @since\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @since 3.1\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @license\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @license FOO\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @license FOO\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"allowedLicenses":["BAR","BAX"]}])),
            None,
        ),
        (
            "\n      /**\n       * @license MIT-7\n       * Some extra text...\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @license (MIT OR GPL-2.5)\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @license MIT\n       * Some extra text\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"licensePattern":"[\\s\\S]*"}])),
            None,
        ),
        (
            "\n      /**\n       * @author\n       */\n      function quux (foo) {\n\n      }\n      ",
            None,
            None,
        ),
        (
            "\n      /**\n       * @author Brett Zamir\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"allowedAuthors":["Gajus Kuizinas","golopot"]}])),
            None,
        ),
        (
            "\n      /**\n       * @variation\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"numericOnlyVariation":true}])),
            None,
        ),
        (
            "\n      /**\n       * @variation 5.2\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"numericOnlyVariation":true}])),
            None,
        ),
        (
            "\n      /**\n       * @license license-prefix Oops\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"licensePattern":"(?<=license-prefix ).*"}])),
            None,
        ),
        (
            "\n      /**\n       * @license Oops\n       * Copyright 2022\n       */\n      function quux (foo) {\n\n      }\n      ",
            Some(json!([{"licensePattern":"^([^\n]+)\nCopyright"}])),
            None,
        ),
        (
            "\n        /**\n         * @import BadImportIgnoredByThisRule\n         */\n        /**\n         * @import {AnotherBadImportIgnoredByThisRule} from\n         */\n      ",
            None,
            None,
        ),
        ("function f() {} /** @version 1.0 */", None, None),
        ("/** @since 9007199254740992.1.0 */", None, None),
        ("/** @variation 0 */", Some(json!([{"numericOnlyVariation":true}])), None),
        (
            "/** @ver 1.0 */",
            None,
            Some(json!({"settings":{"jsdoc":{"tagNamePreference":{"version":"ver"}}}})),
        ),
        (
            "/**\n * @license License: Bad\n * License: Unknown\n */",
            Some(json!([{"licensePattern": "License: (\\w+)"}])),
            None,
        ),
        (
            "/** @since 1.0.0 */",
            None,
            Some(json!({"settings":{"jsdoc":{"tagNamePreference":{"since":false}}}})),
        ),
    ];

    Tester::new(CheckValues::NAME, CheckValues::PLUGIN, pass, fail).test_and_snapshot();
}
