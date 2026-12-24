use schemars::JsonSchema;
use serde::Deserialize;

use oxc_ast::{AstKind, ast::Expression};
use oxc_diagnostics::OxcDiagnostic;
use oxc_macros::declare_oxc_lint;
use oxc_span::Span;
use oxc_str::JSStr;

use crate::{context::LintContext, rule::Rule};

fn deprecated_function(deprecated: &str, new: &str, span: Span) -> OxcDiagnostic {
    OxcDiagnostic::warn(format!("{deprecated:?} has been deprecated in favor of {new:?}"))
        .with_label(span)
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct JestConfig {
    /// The version of Jest being used.
    version: usize,
}

impl Default for JestConfig {
    fn default() -> Self {
        Self { version: 29 }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct JestConfigJson {
    /// The version of Jest being used.
    version: &'static str,
}

impl Default for JestConfigJson {
    fn default() -> Self {
        Self { version: "29" }
    }
}

#[derive(Debug, Default, Clone)]
pub struct NoDeprecatedFunctions(Box<NoDeprecatedFunctionsConfig>);

#[derive(Debug, Default, Clone, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoDeprecatedFunctionsConfig {
    /// Jest configuration options.
    /// Deprecated config, it will be removed in future versions.
    /// Use please instead { "settings": { "jest": {"version": 29 } } } in `Oxlint config file`.
    /// Beware the value from the config have higher priority than the rule config.
    #[schemars(with = "JestConfigJson")]
    jest: JestConfig,
}

impl std::ops::Deref for NoDeprecatedFunctions {
    type Target = NoDeprecatedFunctionsConfig;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Over the years Jest has accrued some debt in the form of functions that have
    /// either been renamed for clarity, or replaced with more powerful APIs.
    ///
    /// This rule can also autofix a number of these deprecations for you.
    ///
    /// #### `jest.resetModuleRegistry`
    ///
    /// This function was renamed to `resetModules` in Jest 15 and removed in Jest 27.
    ///
    /// #### `jest.addMatchers`
    ///
    /// This function was replaced with `expect.extend` in Jest 17 and removed in Jest 27.
    ///
    /// #### `require.requireActual` & `require.requireMock`
    ///
    /// These functions were replaced in Jest 21 and removed in Jest 26.
    ///
    /// Originally, the `requireActual` and `requireMock` functions were placed
    /// onto the `require` function.
    ///
    /// These functions were later moved onto the `jest` object in order to be easier
    /// for type checkers to handle, and their use via `require` deprecated. Finally,
    /// the release of Jest 26 saw them removed from the `require` function altogether.
    ///
    /// #### `jest.runTimersToTime`
    ///
    /// This function was renamed to `advanceTimersByTime` in Jest 22 and removed in Jest 27.
    ///
    /// #### `jest.genMockFromModule`
    ///
    /// This function was renamed to `createMockFromModule` in Jest 26, and is scheduled for removal in Jest 30.
    ///
    /// ### Why is this bad?
    ///
    /// While typically these deprecated functions are kept in the codebase for a number
    /// of majors, eventually they are removed completely.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```javascript
    /// jest.resetModuleRegistry // since Jest 15
    /// jest.addMatchers // since Jest 17
    /// ```
    NoDeprecatedFunctions,
    jest,
    style,
    recommended,
    fix,
    config = NoDeprecatedFunctionsConfig,
    version = "0.0.18",
    short_description = "Disallow Jest functions that have been deprecated, renamed, or replaced.",
);

fn deprecated_functions_map(
    object: &str,
    property: &str,
) -> Option<(usize, &'static str, &'static str)> {
    match (object, property) {
        ("jest", "resetModuleRegistry") => {
            Some((15, "jest.resetModuleRegistry", "jest.resetModules"))
        }
        ("jest", "addMatchers") => Some((17, "jest.addMatchers", "expect.extend")),
        ("require", "requireMock") => Some((21, "require.requireMock", "jest.requireMock")),
        ("require", "requireActual") => Some((21, "require.requireActual", "jest.requireActual")),
        ("jest", "runTimersToTime") => {
            Some((22, "jest.runTimersToTime", "jest.advanceTimersByTime"))
        }
        ("jest", "genMockFromModule") => {
            Some((26, "jest.genMockFromModule", "jest.createMockFromModule"))
        }
        _ => None,
    }
}

impl Rule for NoDeprecatedFunctions {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        let version = value
            .get(0)
            .and_then(|v| v.get("jest"))
            .and_then(|v| v.get("version"))
            .and_then(|v| serde_json::Value::as_str(v))
            // Todo: Fixed Me
            // Currently set the default version to the (maybe) latest, to help to find more problems in
            // the codebase. In the future, the version should come from the cli option or the config files,
            // such as `package.json` or `eslint.config.js`.
            .unwrap_or("29");

        let major: Vec<&str> = version.split('.').collect();

        Ok(Self(Box::new(NoDeprecatedFunctionsConfig {
            jest: JestConfig { version: major[0].parse().unwrap_or(29) },
        })))
    }

    fn run<'a>(&self, node: &oxc_semantic::AstNode<'a>, ctx: &LintContext<'a>) {
        // Only `jest.*` / `require.*` member accesses with a statically-known
        // property name can match, so bail before any further work otherwise.
        let (object, property, span) = match node.kind() {
            AstKind::StaticMemberExpression(mem_expr) => {
                let Expression::Identifier(ident) = &mem_expr.object else {
                    return;
                };
                (
                    ctx.row_context().read(ident).name.as_str(),
                    mem_expr.property.name.as_str(),
                    mem_expr.span,
                )
            }
            AstKind::ComputedMemberExpression(mem_expr) => {
                let Expression::Identifier(ident) = &mem_expr.object else {
                    return;
                };
                let Some(name) =
                    mem_expr.static_property_name_in(ctx.row_context()).and_then(JSStr::as_str)
                else {
                    return;
                };
                (ident.name.as_str(), name, mem_expr.span)
            }
            _ => return,
        };

        let Some((base_version, deprecated, replacement)) =
            deprecated_functions_map(object, property)
        else {
            return;
        };

        let jest_version_num: usize = if let Some(jest_version) = ctx.settings().jest.version {
            jest_version
        } else {
            self.jest.version
        };

        if jest_version_num >= base_version {
            ctx.diagnostic_with_fix(deprecated_function(deprecated, replacement, span), |fixer| {
                fixer.replace(span, replacement)
            });
        }
    }
}

#[test]
fn tests() {
    use crate::tester::Tester;

    let pass = vec![
        ("jest", Some(serde_json::json!([{ "jest": { "version": "14" } }]))),
        ("require('fs')", Some(serde_json::json!([{ "jest": { "version": "14" } }]))),
        ("jest.resetModuleRegistry", Some(serde_json::json!([{ "jest": { "version": "14" } }]))),
        ("require.requireActual", Some(serde_json::json!([{ "jest": { "version": "17" } }]))),
        ("jest.genMockFromModule", Some(serde_json::json!([{ "jest": { "version": "25" } }]))),
        ("jest.genMockFromModule", Some(serde_json::json!([{ "jest": { "version": "25.1.1" } }]))),
        ("require.requireActual", Some(serde_json::json!([{ "jest": { "version": "17.2" } }]))),
    ];

    let fail = vec![
        ("jest.resetModuleRegistry", None),
        // replace with `jest.resetModules` in Jest 15
        ("jest.resetModuleRegistry", Some(serde_json::json!([{ "jest": { "version": "16" }}]))),
        // replace with `jest.requireMock` in Jest 17.
        ("jest.addMatchers", Some(serde_json::json!([{ "jest": { "version": "18" }}]))),
        // replace with `jest.requireMock` in Jest 21.
        ("require.requireMock", Some(serde_json::json!([{ "jest": { "version": "22" }}]))),
        // replace with `jest.requireActual` in Jest 21.
        ("require.requireActual", Some(serde_json::json!([{ "jest": { "version": "22" }}]))),
        // replace with `jest.advanceTimersByTime` in Jest 22
        ("jest.runTimersToTime", Some(serde_json::json!([{ "jest": { "version": "23" }}]))),
        // replace with `jest.createMockFromModule` in Jest 26
        ("jest.genMockFromModule", Some(serde_json::json!([{ "jest": { "version": "27" }}]))),
    ];

    let fix = vec![
        (
            "jest.resetModuleRegistry()",
            "jest.resetModules()",
            Some(serde_json::json!([{ "jest": { "version": "21" } }])),
        ),
        (
            "jest.addMatchers",
            "expect.extend",
            Some(serde_json::json!([{ "jest": { "version": "24" } }])),
        ),
        (
            "jest.genMockFromModule",
            "jest.createMockFromModule",
            Some(serde_json::json!([{ "jest": { "version": "26" } }])),
        ),
        (
            "jest.genMockFromModule",
            "jest.createMockFromModule",
            Some(serde_json::json!([{ "jest": { "version": "26.0.0-next.11" } }])),
        ),
        (
            "require.requireMock('./m')",
            "jest.requireMock('./m')",
            Some(serde_json::json!([{ "jest": { "version": "21" } }])),
        ),
        (
            "require.requireActual('./m')",
            "jest.requireActual('./m')",
            Some(serde_json::json!([{ "jest": { "version": "21" } }])),
        ),
    ];

    Tester::new(NoDeprecatedFunctions::NAME, NoDeprecatedFunctions::PLUGIN, pass, fail)
        .with_jest_plugin(true)
        .expect_fix(fix)
        .test_and_snapshot();
}

#[test]
fn test_version_from_config() {
    use crate::tester::Tester;

    let pass = vec![
        ("jest", None, Some(serde_json::json!({ "settings": { "jest": { "version": "14" } }}))),
        (
            "require('fs')",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "14" } }})),
        ),
        (
            "jest.resetModuleRegistry",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "14" } }})),
        ),
        (
            "require.requireActual",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "17" } } })),
        ),
        (
            "jest.genMockFromModule",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "25" } } })),
        ),
        (
            "jest.genMockFromModule",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "25.1.1" } } })),
        ),
        (
            "require.requireActual",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "17.2" } } })),
        ),
    ];

    let fail = vec![
        ("jest.resetModuleRegistry", None, None),
        // replace with `jest.resetModules` in Jest 15
        (
            "jest.resetModuleRegistry",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "16" }}})),
        ),
        // replace with `jest.requireMock` in Jest 17.
        (
            "jest.addMatchers",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "18" }}})),
        ),
        // replace with `jest.requireMock` in Jest 21.
        (
            "require.requireMock",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "22" }}})),
        ),
        // replace with `jest.requireActual` in Jest 21.
        (
            "require.requireActual",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "22" }}})),
        ),
        // replace with `jest.advanceTimersByTime` in Jest 22
        (
            "jest.runTimersToTime",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "23" }}})),
        ),
        // replace with `jest.createMockFromModule` in Jest 26
        (
            "jest.genMockFromModule",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "27" }}})),
        ),
    ];

    let fix = vec![
        (
            "jest.resetModuleRegistry()",
            "jest.resetModules()",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "21" } }})),
        ),
        (
            "jest.addMatchers",
            "expect.extend",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "24" } }})),
        ),
        (
            "jest.genMockFromModule",
            "jest.createMockFromModule",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "26" } }})),
        ),
        (
            "jest.genMockFromModule",
            "jest.createMockFromModule",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "26.0.0-next.11" } }})),
        ),
        (
            "require.requireMock('./m')",
            "jest.requireMock('./m')",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "21" } }})),
        ),
        (
            "require.requireActual('./m')",
            "jest.requireActual('./m')",
            None,
            Some(serde_json::json!({ "settings": { "jest": { "version": "21" } }})),
        ),
    ];

    Tester::new(NoDeprecatedFunctions::NAME, NoDeprecatedFunctions::PLUGIN, pass, fail)
        .with_jest_plugin(true)
        .expect_fix(fix)
        .test_and_snapshot();
}

#[test]
fn test_override() {
    use crate::tester::Tester;

    let pass = vec![
        (
            "jest",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "14" } }})),
        ),
        (
            "require('fs')",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "14" } }})),
        ),
        (
            "jest.resetModuleRegistry",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "14" } }})),
        ),
        (
            "require.requireActual",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "17" } } })),
        ),
        (
            "jest.genMockFromModule",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "25" } } })),
        ),
        (
            "jest.genMockFromModule",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "25.1.1" } } })),
        ),
        (
            "require.requireActual",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "17.2" } } })),
        ),
    ];

    let fail = vec![
        ("jest.resetModuleRegistry", None, None),
        // replace with `jest.resetModules` in Jest 15
        (
            "jest.resetModuleRegistry",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "16" }}})),
        ),
        // replace with `jest.requireMock` in Jest 17.
        (
            "jest.addMatchers",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "18" }}})),
        ),
        // replace with `jest.requireMock` in Jest 21.
        (
            "require.requireMock",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "22" }}})),
        ),
        // replace with `jest.requireActual` in Jest 21.
        (
            "require.requireActual",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "22" }}})),
        ),
        // replace with `jest.advanceTimersByTime` in Jest 22
        (
            "jest.runTimersToTime",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "23" }}})),
        ),
        // replace with `jest.createMockFromModule` in Jest 26
        (
            "jest.genMockFromModule",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "27" }}})),
        ),
    ];

    let fix = vec![
        (
            "jest.resetModuleRegistry()",
            "jest.resetModules()",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "21" } }})),
        ),
        (
            "jest.addMatchers",
            "expect.extend",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "24" } }})),
        ),
        (
            "jest.genMockFromModule",
            "jest.createMockFromModule",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "26" } }})),
        ),
        (
            "jest.genMockFromModule",
            "jest.createMockFromModule",
            Some(serde_json::json!([{ "jest": { "version": "29" } }])),
            Some(serde_json::json!({ "settings": { "jest": { "version": "26.0.0-next.11" } }})),
        ),
    ];

    Tester::new(NoDeprecatedFunctions::NAME, NoDeprecatedFunctions::PLUGIN, pass, fail)
        .with_jest_plugin(true)
        .expect_fix(fix)
        .test_and_snapshot();
}
